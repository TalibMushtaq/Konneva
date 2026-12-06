#![forbid(unsafe_code)]

//! Guarded HTTP client for credential-bearing portal requests.
//!
//! This is the only HTTP implementation a provider should ever see. It refuses
//! redirects, proxies, public HTTP hosts, non-allowlisted schemes/hosts/ports/
//! paths, URL userinfo, and credential-bearing query strings. It binds the
//! client to the Wi-Fi IPv4 address and caps the response size.

use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use konneva_provider_api::{GuardRules, PortalHttp};
use konneva_types::{ExposeSecret, HttpError, HttpObservation, SafeMsg, SecretForm};
use reqwest::Method;
use reqwest::redirect::Policy;
use thiserror::Error;
use url::{Host, Url};

#[derive(Debug, Error)]
pub enum ClientBuildError {
    #[error("failed to build the guarded HTTP client")]
    Build,
}

#[derive(Clone, Debug)]
pub struct GuardedClientConfig {
    pub wifi_ip: Ipv4Addr,
    pub rules: GuardRules,
    /// Allow loopback for local tests only. Production configs must keep this off.
    pub allow_loopback: bool,
    pub max_body_bytes: usize,
    pub connect_timeout: Duration,
    pub total_timeout: Duration,
}

impl GuardedClientConfig {
    pub fn new(wifi_ip: Ipv4Addr, rules: GuardRules) -> Self {
        Self {
            wifi_ip,
            rules,
            allow_loopback: false,
            max_body_bytes: 256 * 1024,
            connect_timeout: Duration::from_secs(4),
            total_timeout: Duration::from_secs(8),
        }
    }
}

pub struct GuardedHttpClient {
    client: reqwest::Client,
    rules: GuardRules,
    allow_loopback: bool,
    max_body_bytes: usize,
}

impl GuardedHttpClient {
    pub fn new(config: GuardedClientConfig) -> Result<Self, ClientBuildError> {
        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .cookie_store(true)
            .local_address(IpAddr::V4(config.wifi_ip))
            .connect_timeout(config.connect_timeout)
            .timeout(config.total_timeout)
            .user_agent(format!("Konneva/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| ClientBuildError::Build)?;

        Ok(Self {
            client,
            rules: config.rules,
            allow_loopback: config.allow_loopback,
            max_body_bytes: config.max_body_bytes,
        })
    }

    pub fn rules(&self) -> &GuardRules {
        &self.rules
    }

    async fn request(
        &self,
        method: Method,
        url: Url,
        form: Option<SecretForm>,
    ) -> Result<HttpObservation, HttpError> {
        self.validate_url(&url, form.is_some())?;

        let started = Instant::now();
        let mut builder = self.client.request(method, url);

        if let Some(form) = form {
            let pairs: Vec<(&str, &str)> = form
                .iter()
                .map(|(name, value)| (name, value.expose_secret()))
                .collect();
            builder = builder.form(&pairs);
        }

        let mut response = builder.send().await.map_err(map_reqwest_error)?;
        let status = response.status().as_u16();

        if (300..400).contains(&status) {
            return Err(HttpError::Blocked(SafeMsg::new(
                "redirect refused by the credential guard",
            )));
        }

        let final_url = response.url().clone();
        let headers = response.headers().clone();
        let mut body = Vec::new();

        while let Some(chunk) = response.chunk().await.map_err(map_reqwest_error)? {
            if body.len().saturating_add(chunk.len()) > self.max_body_bytes {
                return Err(HttpError::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }

        Ok(HttpObservation {
            final_url,
            status,
            headers,
            body,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }

    fn validate_url(&self, url: &Url, credential_bearing: bool) -> Result<(), HttpError> {
        if !url.username().is_empty() || url.password().is_some() {
            return Err(blocked("credentials in the URL are not allowed"));
        }

        if url.fragment().is_some() {
            return Err(blocked("URL fragments are not allowed"));
        }

        if credential_bearing && url.query().is_some() {
            return Err(blocked(
                "credential-bearing requests must not use a query string",
            ));
        }

        if !self
            .rules
            .allowed_schemes
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(url.scheme()))
        {
            return Err(blocked("scheme is not allowed"));
        }

        let host = url.host_str().ok_or_else(|| blocked("URL has no host"))?;
        if !self
            .rules
            .allowed_hosts
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(host))
        {
            return Err(blocked("host is not allowed"));
        }

        let port = url
            .port_or_known_default()
            .ok_or_else(|| blocked("URL has no port"))?;
        if !self.rules.allowed_ports.contains(&port) {
            return Err(blocked("port is not allowed"));
        }

        if !self
            .rules
            .allowed_path_prefixes
            .iter()
            .any(|prefix| path_matches(url.path(), prefix))
        {
            return Err(blocked("path is not allowed"));
        }

        if url.scheme().eq_ignore_ascii_case("http") {
            let Host::Ipv4(ip) = url.host().ok_or_else(|| blocked("URL has no host"))? else {
                return Err(blocked("HTTP portal host must be a literal IPv4 address"));
            };

            let allowed =
                ip.is_private() || ip.is_link_local() || (self.allow_loopback && ip.is_loopback());

            if !allowed {
                return Err(blocked("HTTP portal host must be a private IPv4 address"));
            }
        }

        Ok(())
    }
}

#[async_trait]
impl PortalHttp for GuardedHttpClient {
    async fn get(&self, url: Url) -> Result<HttpObservation, HttpError> {
        self.request(Method::GET, url, None).await
    }

    async fn post_form(&self, url: Url, form: SecretForm) -> Result<HttpObservation, HttpError> {
        self.request(Method::POST, url, Some(form)).await
    }
}

fn blocked(message: &str) -> HttpError {
    HttpError::Blocked(SafeMsg::new(message))
}

fn path_matches(path: &str, prefix: &str) -> bool {
    if prefix == "/" {
        return true;
    }

    let prefix = prefix.trim_end_matches('/');
    path == prefix || path.starts_with(&format!("{prefix}/"))
}

fn map_reqwest_error(error: reqwest::Error) -> HttpError {
    if error.is_timeout() {
        HttpError::Timeout
    } else if error.is_connect() {
        HttpError::Connect
    } else {
        HttpError::Other(SafeMsg::new("HTTP request failed"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use konneva_types::SecretString;
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn server_url(server: &MockServer, path: &str) -> Url {
        Url::parse(&format!("{}{}", server.uri(), path)).expect("valid mock URL")
    }

    fn config(server: &MockServer, path_prefix: &str) -> GuardedClientConfig {
        let uri = Url::parse(&server.uri()).expect("valid mock URI");
        let port = uri.port().expect("mock server port");
        let mut config = GuardedClientConfig::new(
            "127.0.0.1".parse().expect("valid IPv4"),
            GuardRules::http("127.0.0.1", port, path_prefix),
        );
        config.allow_loopback = true;
        config.max_body_bytes = 1024;
        config.connect_timeout = Duration::from_secs(1);
        config.total_timeout = Duration::from_secs(2);
        config
    }

    #[tokio::test]
    async fn allows_allowlisted_get() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/login"))
            .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
            .mount(&server)
            .await;

        let client = GuardedHttpClient::new(config(&server, "/login")).expect("client");
        let observation = client
            .get(server_url(&server, "/login"))
            .await
            .expect("request should pass");

        assert_eq!(observation.status, 200);
        assert_eq!(observation.body_text(), "ok");
    }

    #[tokio::test]
    async fn posts_a_form_with_one_credential_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/login.xml"))
            .and(body_string_contains("password=hunter2"))
            .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
            .mount(&server)
            .await;

        let client = GuardedHttpClient::new(config(&server, "/login.xml")).expect("client");
        let mut form = SecretForm::new();
        form.push_public("mode", "191");
        form.push_public("username", "student");
        form.push_secret("password", SecretString::from("hunter2"));

        let observation = client
            .post_form(server_url(&server, "/login.xml"), form)
            .await
            .expect("request should pass");

        assert_eq!(observation.status, 200);
    }

    #[tokio::test]
    async fn refuses_redirects() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/redirect"))
            .respond_with(
                ResponseTemplate::new(302).insert_header("Location", "http://198.51.100.7/login"),
            )
            .mount(&server)
            .await;

        let client = GuardedHttpClient::new(config(&server, "/")).expect("client");
        let error = client
            .get(server_url(&server, "/redirect"))
            .await
            .expect_err("redirect must be refused");

        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_public_http_hosts() {
        let rules = GuardRules::http("198.51.100.7", 8090, "/login.xml");
        let config = GuardedClientConfig::new("127.0.0.1".parse().expect("IPv4"), rules);
        let client = GuardedHttpClient::new(config).expect("client");
        let url = Url::parse("http://198.51.100.7:8090/login.xml").expect("URL");

        let error = client
            .get(url)
            .await
            .expect_err("public HTTP host must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_wrong_port_host_and_path() {
        let server = MockServer::start().await;
        let uri = Url::parse(&server.uri()).expect("URI");
        let port = uri.port().expect("port");

        let wrong_port_rules = GuardRules::http("127.0.0.1", port + 1, "/login");
        let mut wrong_port_config =
            GuardedClientConfig::new("127.0.0.1".parse().expect("IPv4"), wrong_port_rules);
        wrong_port_config.allow_loopback = true;
        let client = GuardedHttpClient::new(wrong_port_config).expect("client");
        let error = client
            .get(server_url(&server, "/login"))
            .await
            .expect_err("wrong port must fail");
        assert!(matches!(error, HttpError::Blocked(_)));

        let wrong_host_rules = GuardRules::http("example.com", port, "/login");
        let mut wrong_host_config =
            GuardedClientConfig::new("127.0.0.1".parse().expect("IPv4"), wrong_host_rules);
        wrong_host_config.allow_loopback = true;
        let client = GuardedHttpClient::new(wrong_host_config).expect("client");
        let error = client
            .get(server_url(&server, "/login"))
            .await
            .expect_err("wrong host must fail");
        assert!(matches!(error, HttpError::Blocked(_)));

        let client = GuardedHttpClient::new(config(&server, "/other")).expect("client");
        let error = client
            .get(server_url(&server, "/login"))
            .await
            .expect_err("wrong path must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_query_strings_for_credential_requests() {
        let server = MockServer::start().await;
        let client = GuardedHttpClient::new(config(&server, "/login.xml")).expect("client");
        let url = server_url(&server, "/login.xml?token=abc");
        let form = SecretForm::new();

        let error = client
            .post_form(url, form)
            .await
            .expect_err("query must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn refuses_url_userinfo() {
        let server = MockServer::start().await;
        let client = GuardedHttpClient::new(config(&server, "/login")).expect("client");
        let url = Url::parse(&format!(
            "http://user:pass@127.0.0.1:{}/login",
            Url::parse(&server.uri())
                .expect("URI")
                .port()
                .expect("port")
        ))
        .expect("URL");

        let error = client.get(url).await.expect_err("userinfo must fail");
        assert!(matches!(error, HttpError::Blocked(_)));
    }

    #[tokio::test]
    async fn times_out_slow_responses() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/slow"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(500))
                    .set_body_string("late"),
            )
            .mount(&server)
            .await;

        let mut config = config(&server, "/slow");
        config.total_timeout = Duration::from_millis(50);
        let client = GuardedHttpClient::new(config).expect("client");

        let error = client
            .get(server_url(&server, "/slow"))
            .await
            .expect_err("slow response must time out");
        assert!(matches!(error, HttpError::Timeout));
    }

    #[tokio::test]
    async fn caps_response_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/large"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![b'x'; 64]))
            .mount(&server)
            .await;

        let mut config = config(&server, "/large");
        config.max_body_bytes = 8;
        let client = GuardedHttpClient::new(config).expect("client");

        let error = client
            .get(server_url(&server, "/large"))
            .await
            .expect_err("oversized body must fail");
        assert!(matches!(error, HttpError::TooLarge));
    }
}
