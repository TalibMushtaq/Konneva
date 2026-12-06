#![forbid(unsafe_code)]

//! Sophos/Cyberoam captive-portal provider.
//!
//! Protocol source: `docs/protocol-sophos.md`. The success shape was captured
//! live on 2026-12-06 and the generic invalid-credential shape on 2026-12-07;
//! the challenge shape is inferred from the portal's client JavaScript and is
//! covered by contract tests. The provider makes one attempt, never
//! retries/sleeps, and never logs a response body.

use std::net::Ipv4Addr;

use async_trait::async_trait;
use konneva_provider_api::{
    Capabilities, DetectVerdict, GuardRules, LoginContext, LoginResult, PortalProvider,
    ProviderError, TransientReason,
};
use konneva_types::{
    ConfigError, Credentials, HttpError, ProbeObservation, ProviderConfig, ProviderId, SafeMsg,
    SecretForm, SettingsSchema,
};
use url::Url;

pub const DEFAULT_PORT: u16 = 8090;
pub const DEFAULT_LOGIN_PATH: &str = "/login.xml";
pub const DEFAULT_MODE: u16 = 191;
pub const DEFAULT_PRODUCT_TYPE: u16 = 0;

#[derive(Debug, Default, Clone, Copy)]
pub struct SophosProvider;

impl SophosProvider {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PortalProvider for SophosProvider {
    fn id(&self) -> ProviderId {
        ProviderId::new("sophos").expect("static provider id is valid")
    }

    fn display_name(&self) -> &'static str {
        "Sophos Captive Portal"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            supports_logout: false,
            reports_session_expiry: false,
            reports_session_limit: false,
            needs_extra_fields: true,
            uses_https: false,
        }
    }

    fn detect(&self, probe: &ProbeObservation, _config: &ProviderConfig) -> DetectVerdict {
        if probe.status != 200 {
            return DetectVerdict::NoMatch;
        }

        let body = probe.body_text().to_ascii_lowercase();
        let markers = [
            "httpclient.js",
            "cyberoamajax.js",
            "login.xml",
            "mode=191",
            "sign in to access this network",
            "sophos",
            "cyberoam",
        ];
        let hits = markers
            .iter()
            .filter(|marker| body.contains(**marker))
            .count();

        match hits {
            0 => DetectVerdict::NoMatch,
            1 => DetectVerdict::Unsure,
            _ => DetectVerdict::Match,
        }
    }

    fn validate_config(&self, config: &ProviderConfig) -> Result<(), ConfigError> {
        config_host(config)?;
        config_port(config)?;
        config_path(config)?;
        Ok(())
    }

    fn settings_schema(&self) -> SettingsSchema {
        serde_schema()
    }

    fn guard_rules(&self, config: &ProviderConfig) -> GuardRules {
        let host = config_host(config).unwrap_or(Ipv4Addr::new(192, 0, 2, 1));
        let port = config_port(config).unwrap_or(DEFAULT_PORT);
        let path = config_path(config).unwrap_or_else(|_| DEFAULT_LOGIN_PATH.to_string());
        GuardRules::http(host.to_string(), port, path)
    }

    async fn login(&self, ctx: &LoginContext, credentials: &Credentials) -> LoginResult {
        let host = match config_host(&ctx.config) {
            Ok(host) => host,
            Err(error) => return unexpected_config(error),
        };
        let port = match config_port(&ctx.config) {
            Ok(port) => port,
            Err(error) => return unexpected_config(error),
        };
        let path = match config_path(&ctx.config) {
            Ok(path) => path,
            Err(error) => return unexpected_config(error),
        };
        let mode = ctx.config.get_u16("mode").unwrap_or(DEFAULT_MODE);
        let product_type = ctx
            .config
            .get_u16("productType")
            .unwrap_or(DEFAULT_PRODUCT_TYPE);

        let url = match Url::parse(&format!("http://{host}:{port}{path}")) {
            Ok(url) => url,
            Err(_) => return LoginResult::Unexpected(SafeMsg::new("invalid Sophos login URL")),
        };

        let mut form = SecretForm::new();
        form.push_public("mode", mode.to_string());
        form.push_secret("username", credentials.username.clone());
        form.push_secret("password", credentials.password.clone());
        form.push_public("a", ctx.now_ms.to_string());
        form.push_public("producttype", product_type.to_string());

        let observation = match ctx.http.post_form(url, form).await {
            Ok(observation) => observation,
            Err(error) => return map_http_error(error),
        };

        if observation.status >= 500 {
            return LoginResult::Transient(TransientReason::Http5xx);
        }
        if !(200..300).contains(&observation.status) {
            return LoginResult::Unexpected(SafeMsg::new("unexpected Sophos HTTP status"));
        }

        match parse_response(&observation.body_text()) {
            Some(response) if response.status.eq_ignore_ascii_case("LIVE") => {
                if response
                    .message
                    .as_deref()
                    .is_some_and(|message| message.to_ascii_lowercase().contains("already"))
                {
                    LoginResult::AlreadyAuthenticated
                } else {
                    LoginResult::Success
                }
            }
            Some(response) if response.status.eq_ignore_ascii_case("LOGIN") => {
                classify_login_failure(response.message.as_deref())
            }
            Some(response) if response.status.eq_ignore_ascii_case("CHALLENGE") => {
                LoginResult::Unexpected(SafeMsg::new(
                    "portal requires a challenge/OTP; v1 does not automate this",
                ))
            }
            Some(_) => LoginResult::Unexpected(SafeMsg::new("unknown Sophos login status")),
            None => {
                LoginResult::Unexpected(SafeMsg::new("Sophos login response had no status element"))
            }
        }
    }

    async fn logout(&self, _ctx: &LoginContext) -> Result<(), ProviderError> {
        Err(ProviderError::Unsupported)
    }
}

fn config_host(config: &ProviderConfig) -> Result<Ipv4Addr, ConfigError> {
    let host = config.require_str("portalHost")?;
    let ip = host.parse::<Ipv4Addr>().map_err(|_| {
        ConfigError::Unsafe("portalHost must be a literal IPv4 address".to_string())
    })?;

    if ip.is_private() || ip.is_link_local() || ip.is_loopback() {
        Ok(ip)
    } else {
        Err(ConfigError::Unsafe(
            "portalHost must be a private IPv4 address".to_string(),
        ))
    }
}

fn config_port(config: &ProviderConfig) -> Result<u16, ConfigError> {
    let port = config.get_u16("portalPort").unwrap_or(DEFAULT_PORT);
    if port == 0 {
        return Err(ConfigError::Invalid {
            key: "portalPort".to_string(),
            reason: "port must be between 1 and 65535".to_string(),
        });
    }
    Ok(port)
}

fn config_path(config: &ProviderConfig) -> Result<String, ConfigError> {
    let path = config
        .get_str("loginPath")
        .unwrap_or(DEFAULT_LOGIN_PATH)
        .to_string();

    if !path.starts_with('/') || path.contains('?') || path.contains('#') || path.contains("//") {
        return Err(ConfigError::Unsafe(
            "loginPath must be a simple absolute path".to_string(),
        ));
    }

    Ok(path)
}

#[derive(Debug, PartialEq, Eq)]
struct PortalResponse {
    status: String,
    message: Option<String>,
}

fn parse_response(body: &str) -> Option<PortalResponse> {
    let document = roxmltree::Document::parse(body).ok()?;
    let status = document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name().eq_ignore_ascii_case("status"))?;
    let status_text = status.text()?.trim();
    if status_text.is_empty() {
        return None;
    }

    let message = document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name().eq_ignore_ascii_case("message"))
        .and_then(|node| node.text())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty());

    Some(PortalResponse {
        status: status_text.to_string(),
        message,
    })
}

/// Sophos returns `LOGIN` for every rejected credential flow. The message is
/// the only way to tell a plain bad password from a session/data limit until
/// the real limit shapes are captured. All three results are permanent, so a
/// misclassification still cannot trigger an automatic retry.
fn classify_login_failure(message: Option<&str>) -> LoginResult {
    let message = message.unwrap_or("").to_ascii_lowercase();

    if message.contains("maximum login limit")
        || message.contains("session limit")
        || (message.contains("concurrent") && message.contains("limit"))
    {
        LoginResult::SessionLimitReached
    } else if message.contains("data transfer")
        || message.contains("data limit")
        || message.contains("data usage")
        || message.contains("usage limit")
        || message.contains("fair usage")
    {
        LoginResult::AccountBlocked(SafeMsg::new(
            "portal says the account is over its data/usage limit",
        ))
    } else {
        LoginResult::InvalidCredentials
    }
}

fn map_http_error(error: HttpError) -> LoginResult {
    match error {
        HttpError::Timeout => LoginResult::Transient(TransientReason::Timeout),
        HttpError::Connect => LoginResult::Transient(TransientReason::Connect),
        HttpError::Dns => LoginResult::Transient(TransientReason::Dns),
        HttpError::Tls => LoginResult::Unexpected(SafeMsg::new("TLS validation failed")),
        HttpError::TooLarge => {
            LoginResult::Unexpected(SafeMsg::new("portal response was too large"))
        }
        HttpError::Blocked(message) => LoginResult::Unexpected(message),
        HttpError::InvalidUrl(message) => LoginResult::Unexpected(message),
        HttpError::Other(message) => LoginResult::Unexpected(message),
    }
}

fn unexpected_config(error: ConfigError) -> LoginResult {
    LoginResult::Unexpected(SafeMsg::new(format!("invalid Sophos config: {error}")))
}

fn serde_schema() -> SettingsSchema {
    use konneva_types::{FieldKind, FieldSchema};

    SettingsSchema {
        fields: vec![
            FieldSchema {
                key: "portalHost".to_string(),
                label: "Portal host".to_string(),
                kind: FieldKind::Text,
                required: true,
                default: None,
                help: Some(
                    "Private IPv4 address of the captive portal (usually the gateway).".to_string(),
                ),
            },
            FieldSchema {
                key: "portalPort".to_string(),
                label: "Portal port".to_string(),
                kind: FieldKind::Number,
                required: false,
                default: Some(serde_json::json!(DEFAULT_PORT)),
                help: Some("Sophos captive portals commonly use 8090.".to_string()),
            },
            FieldSchema {
                key: "loginPath".to_string(),
                label: "Login path".to_string(),
                kind: FieldKind::Text,
                required: false,
                default: Some(serde_json::json!(DEFAULT_LOGIN_PATH)),
                help: Some("Path of the login endpoint.".to_string()),
            },
            FieldSchema {
                key: "mode".to_string(),
                label: "Login mode".to_string(),
                kind: FieldKind::Number,
                required: false,
                default: Some(serde_json::json!(DEFAULT_MODE)),
                help: Some("Captured value: 191.".to_string()),
            },
            FieldSchema {
                key: "productType".to_string(),
                label: "Product type".to_string(),
                kind: FieldKind::Number,
                required: false,
                default: Some(serde_json::json!(DEFAULT_PRODUCT_TYPE)),
                help: Some("Captured desktop value: 0.".to_string()),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use http::HeaderMap;
    use konneva_provider_api::PortalHttp;
    use konneva_types::{ExposeSecret, HttpError, HttpObservation, ProviderConfig, WifiSnapshot};
    use serde_json::json;

    fn config() -> ProviderConfig {
        let mut map = serde_json::Map::new();
        map.insert("portalHost".to_string(), json!("10.0.0.1"));
        map.insert("portalPort".to_string(), json!(8090));
        ProviderConfig(map)
    }

    fn credentials() -> Credentials {
        Credentials::new("student", "hunter2")
    }

    fn observation(body: &str, status: u16) -> HttpObservation {
        HttpObservation {
            final_url: Url::parse("http://10.0.0.1:8090/login.xml").expect("valid URL"),
            status,
            headers: HeaderMap::new(),
            body: body.as_bytes().to_vec(),
            elapsed_ms: 1,
        }
    }

    #[derive(Debug, Clone)]
    struct RequestRecord {
        url: Url,
        fields: Vec<(String, String)>,
    }

    struct MockHttp {
        response: Result<HttpObservation, HttpError>,
        requests: Arc<Mutex<Vec<RequestRecord>>>,
    }

    impl MockHttp {
        fn new(response: Result<HttpObservation, HttpError>) -> Self {
            Self {
                response,
                requests: Arc::new(Mutex::new(Vec::new())),
            }
        }

        fn request_count(&self) -> usize {
            self.requests.lock().expect("request lock").len()
        }

        fn fields(&self) -> HashMap<String, String> {
            self.requests
                .lock()
                .expect("request lock")
                .first()
                .map(|request| request.fields.iter().cloned().collect())
                .unwrap_or_default()
        }
    }

    #[async_trait]
    impl PortalHttp for MockHttp {
        async fn get(&self, _url: Url) -> Result<HttpObservation, HttpError> {
            Err(HttpError::Other(SafeMsg::new("unexpected GET")))
        }

        async fn post_form(
            &self,
            url: Url,
            form: SecretForm,
        ) -> Result<HttpObservation, HttpError> {
            let fields = form
                .iter()
                .map(|(name, value)| (name.to_string(), value.expose_secret().to_string()))
                .collect();
            self.requests
                .lock()
                .expect("request lock")
                .push(RequestRecord { url, fields });
            self.response.clone()
        }
    }

    fn context(http: Arc<MockHttp>) -> LoginContext {
        LoginContext {
            config: config(),
            snapshot: WifiSnapshot::default(),
            portal_url: Url::parse("http://10.0.0.1:8090/").expect("valid URL"),
            http,
            now_ms: 1_700_000_000_000,
        }
    }

    const LIVE_XML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/captured/login-response-live.xml"
    ));
    const LOGIN_XML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/captured/login-response-login.xml"
    ));
    const CHALLENGE_XML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/captured/login-response-challenge.xml"
    ));
    const PAGE_HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/captured/login-page-reduced.html"
    ));
    const SYNTHETIC_SESSION_LIMIT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/synthetic/login-session-limit.xml"
    ));
    const SYNTHETIC_DATA_LIMIT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/synthetic/login-data-limit.xml"
    ));
    const SYNTHETIC_ALREADY_AUTHENTICATED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/synthetic/login-already-authenticated.xml"
    ));
    const SYNTHETIC_EXPIRED_SESSION: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/synthetic/login-expired-session.xml"
    ));
    const SYNTHETIC_MALFORMED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/synthetic/login-malformed.xml"
    ));
    const SYNTHETIC_UNEXPECTED_STATUS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/fixtures/sophos/synthetic/login-unexpected-status.xml"
    ));

    async fn login_with_body(body: &str) -> LoginResult {
        let http = Arc::new(MockHttp::new(Ok(observation(body, 200))));
        SophosProvider.login(&context(http), &credentials()).await
    }

    #[test]
    fn detects_the_captured_portal_page() {
        let probe = ProbeObservation {
            requested_url: Url::parse("http://10.0.0.1:8090/").expect("URL"),
            final_url: Url::parse("http://10.0.0.1:8090/").expect("URL"),
            status: 200,
            headers: HeaderMap::new(),
            body_excerpt: PAGE_HTML.as_bytes().to_vec(),
            elapsed_ms: 1,
        };

        assert_eq!(
            SophosProvider.detect(&probe, &config()),
            DetectVerdict::Match
        );
    }

    #[test]
    fn does_not_detect_an_unrelated_page() {
        let probe = ProbeObservation {
            requested_url: Url::parse("http://10.0.0.1:8090/").expect("URL"),
            final_url: Url::parse("http://10.0.0.1:8090/").expect("URL"),
            status: 200,
            headers: HeaderMap::new(),
            body_excerpt: b"<html><title>Welcome to the hotel</title></html>".to_vec(),
            elapsed_ms: 1,
        };

        assert_eq!(
            SophosProvider.detect(&probe, &config()),
            DetectVerdict::NoMatch
        );
    }

    #[test]
    fn rejects_public_http_hosts() {
        let mut map = serde_json::Map::new();
        map.insert("portalHost".to_string(), json!("198.51.100.7"));
        map.insert("portalPort".to_string(), json!(8090));
        let config = ProviderConfig(map);

        assert!(matches!(
            SophosProvider.validate_config(&config),
            Err(ConfigError::Unsafe(_))
        ));
    }

    #[tokio::test]
    async fn success_sends_exactly_one_expected_form() {
        let http = Arc::new(MockHttp::new(Ok(observation(LIVE_XML, 200))));
        let result = SophosProvider
            .login(&context(http.clone()), &credentials())
            .await;

        assert_eq!(result, LoginResult::Success);
        assert_eq!(http.request_count(), 1);

        let fields = http.fields();
        assert_eq!(fields.get("mode").map(String::as_str), Some("191"));
        assert_eq!(fields.get("username").map(String::as_str), Some("student"));
        assert_eq!(fields.get("password").map(String::as_str), Some("hunter2"));
        assert_eq!(fields.get("producttype").map(String::as_str), Some("0"));
        assert_eq!(fields.get("a").map(String::as_str), Some("1700000000000"));
        let request = http.requests.lock().expect("request lock");
        assert_eq!(request[0].url.path(), "/login.xml");
    }

    #[tokio::test]
    async fn login_status_maps_to_invalid_credentials() {
        let http = Arc::new(MockHttp::new(Ok(observation(LOGIN_XML, 200))));
        let result = SophosProvider
            .login(&context(http.clone()), &credentials())
            .await;

        assert_eq!(result, LoginResult::InvalidCredentials);
        assert_eq!(http.request_count(), 1);
    }

    #[tokio::test]
    async fn challenge_maps_to_unexpected() {
        let http = Arc::new(MockHttp::new(Ok(observation(CHALLENGE_XML, 200))));
        let result = SophosProvider.login(&context(http), &credentials()).await;

        assert!(matches!(result, LoginResult::Unexpected(_)));
    }

    #[tokio::test]
    async fn cdata_status_is_parsed() {
        let body = r#"<requestresponse><status><![CDATA[LIVE]]></status></requestresponse>"#;
        let http = Arc::new(MockHttp::new(Ok(observation(body, 200))));
        let result = SophosProvider.login(&context(http), &credentials()).await;

        assert_eq!(result, LoginResult::Success);
    }

    #[tokio::test]
    async fn http_500_is_transient() {
        let http = Arc::new(MockHttp::new(Ok(observation("", 500))));
        let result = SophosProvider.login(&context(http), &credentials()).await;

        assert_eq!(result, LoginResult::Transient(TransientReason::Http5xx));
    }

    #[tokio::test]
    async fn timeout_is_transient() {
        let http = Arc::new(MockHttp::new(Err(HttpError::Timeout)));
        let result = SophosProvider.login(&context(http), &credentials()).await;

        assert_eq!(result, LoginResult::Transient(TransientReason::Timeout));
    }

    #[tokio::test]
    async fn unexpected_html_is_not_retried() {
        let http = Arc::new(MockHttp::new(Ok(observation(
            "<html>unexpected challenge</html>",
            200,
        ))));
        let result = SophosProvider.login(&context(http), &credentials()).await;

        assert!(matches!(result, LoginResult::Unexpected(_)));
    }

    #[tokio::test]
    async fn already_authenticated_maps_to_already_authenticated() {
        let result = login_with_body(SYNTHETIC_ALREADY_AUTHENTICATED).await;
        assert_eq!(result, LoginResult::AlreadyAuthenticated);
    }

    #[tokio::test]
    async fn expired_session_is_a_permanent_credential_failure() {
        let result = login_with_body(SYNTHETIC_EXPIRED_SESSION).await;
        assert_eq!(result, LoginResult::InvalidCredentials);
    }

    #[tokio::test]
    async fn session_limit_message_maps_to_permanent_session_limit() {
        let result = login_with_body(SYNTHETIC_SESSION_LIMIT).await;
        assert_eq!(result, LoginResult::SessionLimitReached);
    }

    #[tokio::test]
    async fn data_limit_message_maps_to_blocked() {
        let result = login_with_body(SYNTHETIC_DATA_LIMIT).await;
        assert!(matches!(result, LoginResult::AccountBlocked(_)));
    }

    #[tokio::test]
    async fn malformed_xml_is_unexpected() {
        let result = login_with_body(SYNTHETIC_MALFORMED).await;
        assert!(matches!(result, LoginResult::Unexpected(_)));
    }

    #[tokio::test]
    async fn unknown_status_is_unexpected() {
        let result = login_with_body(SYNTHETIC_UNEXPECTED_STATUS).await;
        assert!(matches!(result, LoginResult::Unexpected(_)));
    }

    #[tokio::test]
    async fn redirect_block_is_unexpected_and_not_followed() {
        let http = Arc::new(MockHttp::new(Err(HttpError::Blocked(SafeMsg::new(
            "redirect refused by the credential guard",
        )))));
        let result = SophosProvider.login(&context(http), &credentials()).await;
        assert!(matches!(result, LoginResult::Unexpected(_)));
    }

    #[tokio::test]
    async fn connection_refused_is_transient_connect() {
        let http = Arc::new(MockHttp::new(Err(HttpError::Connect)));
        let result = SophosProvider.login(&context(http), &credentials()).await;
        assert_eq!(result, LoginResult::Transient(TransientReason::Connect));
    }

    #[tokio::test]
    async fn oversized_response_is_not_dumped() {
        let http = Arc::new(MockHttp::new(Err(HttpError::TooLarge)));
        let result = SophosProvider.login(&context(http), &credentials()).await;
        assert!(matches!(result, LoginResult::Unexpected(_)));
    }

    #[tokio::test]
    async fn provider_never_echoes_a_response_body_sentinel() {
        let body = "<requestresponse><status><![CDATA[UNKNOWN_STATE]]></status><message><![CDATA[ROGUE_BODY_SENTINEL]]></message></requestresponse>";
        let result = login_with_body(body).await;

        assert!(!format!("{result:?}").contains("ROGUE_BODY_SENTINEL"));
    }

    #[tokio::test]
    async fn shared_contract_success_makes_one_post_with_no_preflight_get() {
        let (result, http) = konneva_testkit::run_single_login_contract(
            &SophosProvider,
            config(),
            WifiSnapshot::default(),
            Url::parse("http://10.0.0.1:8090/").expect("valid URL"),
            1_700_000_000_000,
            &credentials(),
            observation(LIVE_XML, 200),
        )
        .await;

        assert_eq!(result, LoginResult::Success);
        let calls = http.calls();
        assert_eq!(calls.len(), 1, "no cookie/CSRF preflight should be needed");
        assert_eq!(calls[0].0, "POST");
    }

    #[test]
    fn guard_rules_cannot_weaken_the_hard_rules() {
        assert!(
            SophosProvider
                .guard_rules(&config())
                .hard_rule_violations()
                .is_empty()
        );
    }

    #[test]
    fn schema_has_the_captured_defaults() {
        let schema = SophosProvider.settings_schema();
        assert_eq!(schema.fields.len(), 5);
        assert!(schema.fields.iter().any(|field| {
            field.key == "portalPort" && field.default == Some(json!(DEFAULT_PORT))
        }));
    }
}
