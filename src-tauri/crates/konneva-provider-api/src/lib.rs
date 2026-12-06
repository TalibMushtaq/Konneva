#![forbid(unsafe_code)]

//! Provider contract for Konneva.
//!
//! Provider crates implement [`PortalProvider`]. The core never names a vendor.
//! Providers receive a [`PortalHttp`] handle after the credential guard has
//! passed; they never construct a raw HTTP client or touch the vault.

use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use konneva_types::HttpError;
use thiserror::Error;
use url::Url;

pub use konneva_types::{
    ConfigError, Credentials, HttpObservation, ProbeObservation, ProviderConfig, ProviderId,
    SafeMsg, SecretForm, SettingsSchema, WifiSnapshot,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectVerdict {
    Match,
    NoMatch,
    Unsure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginResult {
    Success,
    AlreadyAuthenticated,
    /// Permanent: zero automatic retries.
    InvalidCredentials,
    /// Permanent until the user acts.
    SessionLimitReached,
    /// Permanent until the user acts.
    AccountBlocked(SafeMsg),
    /// Transient: the reducer applies bounded backoff.
    Transient(TransientReason),
    /// Unexpected response: fail clearly, never dump the body.
    Unexpected(SafeMsg),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransientReason {
    Timeout,
    Connect,
    Dns,
    Http5xx,
    RateLimited,
    NetworkChanged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub supports_logout: bool,
    pub reports_session_expiry: bool,
    pub reports_session_limit: bool,
    pub needs_extra_fields: bool,
    pub uses_https: bool,
}

/// Provider-specific rules that the central credential guard enforces.
///
/// A provider may tighten these rules, never weaken the hard-coded guard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardRules {
    pub allowed_schemes: Vec<String>,
    pub allowed_hosts: Vec<String>,
    pub allowed_ports: Vec<u16>,
    pub allowed_path_prefixes: Vec<String>,
    pub require_private_ipv4_for_http: bool,
}

impl GuardRules {
    pub fn http(host: impl Into<String>, port: u16, path_prefix: impl Into<String>) -> Self {
        Self {
            allowed_schemes: vec!["http".to_string()],
            allowed_hosts: vec![host.into()],
            allowed_ports: vec![port],
            allowed_path_prefixes: vec![path_prefix.into()],
            require_private_ipv4_for_http: true,
        }
    }

    pub fn https(host: impl Into<String>, port: u16, path_prefix: impl Into<String>) -> Self {
        Self {
            allowed_schemes: vec!["https".to_string()],
            allowed_hosts: vec![host.into()],
            allowed_ports: vec![port],
            allowed_path_prefixes: vec![path_prefix.into()],
            require_private_ipv4_for_http: true,
        }
    }

    /// Check that a provider's rules cannot weaken the central guard.
    ///
    /// The HTTP client still enforces these at request time; this method lets
    /// tests fail loudly if a provider tries to allow a public host, a
    /// non-HTTP(S) scheme, a wildcard, or plaintext HTTP without the private
    /// IPv4 requirement.
    pub fn hard_rule_violations(&self) -> Vec<&'static str> {
        let mut violations = Vec::new();

        if self.allowed_schemes.is_empty() {
            violations.push("no scheme is allowed");
        }
        for scheme in &self.allowed_schemes {
            if !matches!(scheme.as_str(), "http" | "https") {
                violations.push("only http and https may be allowed");
            }
        }

        if !self.require_private_ipv4_for_http {
            violations.push("plaintext HTTP must require a private IPv4 host");
        }

        if self.allowed_hosts.is_empty() {
            violations.push("no host is allowed");
        }
        for host in &self.allowed_hosts {
            if host.trim().is_empty() || host == "*" || host.contains('*') {
                violations.push("wildcard or empty host is not allowed");
            }
        }

        if self.allowed_ports.is_empty() || self.allowed_ports.contains(&0) {
            violations.push("ports must be non-empty and non-zero");
        }

        if self.allowed_path_prefixes.is_empty() {
            violations.push("no path prefix is allowed");
        }
        for path in &self.allowed_path_prefixes {
            if !path.starts_with('/')
                || path.contains('?')
                || path.contains('#')
                || path.contains("..")
            {
                violations.push("path prefixes must be simple absolute paths");
            }
        }

        violations
    }
}

/// Result of checking every compiled-in provider against a probe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderSelection {
    None,
    One(ProviderId),
    Multiple(Vec<ProviderId>),
}

/// Select a provider from detection verdicts without silently picking one.
///
/// A caller maps `Multiple` to `NeedsSetup(MultipleProviders)`; this helper is
/// deliberately independent of the state machine so the future Android app can
/// share the same rule.
pub fn select_detected_provider(
    detections: impl IntoIterator<Item = (ProviderId, DetectVerdict)>,
) -> ProviderSelection {
    let mut matches: Vec<ProviderId> = detections
        .into_iter()
        .filter(|(_, verdict)| *verdict == DetectVerdict::Match)
        .map(|(id, _)| id)
        .collect();

    match matches.len() {
        0 => ProviderSelection::None,
        1 => ProviderSelection::One(matches.remove(0)),
        _ => {
            matches.sort_by(|a, b| a.as_str().cmp(b.as_str()));
            ProviderSelection::Multiple(matches)
        }
    }
}

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("unsupported by this provider")]
    Unsupported,
    #[error("provider error: {0}")]
    Internal(SafeMsg),
}

/// HTTP surface exposed to providers.
///
/// The core implements this with a guarded client that enforces redirects,
/// host/port pinning, timeouts, response limits and source binding.
#[async_trait]
pub trait PortalHttp: Send + Sync {
    async fn get(&self, url: Url) -> Result<HttpObservation, HttpError>;
    async fn post_form(&self, url: Url, form: SecretForm) -> Result<HttpObservation, HttpError>;
}

#[derive(Clone)]
pub struct LoginContext {
    pub config: ProviderConfig,
    pub snapshot: WifiSnapshot,
    pub portal_url: Url,
    pub http: Arc<dyn PortalHttp>,
    pub now_ms: u64,
}

impl fmt::Debug for LoginContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginContext")
            .field("config", &self.config)
            .field("snapshot", &self.snapshot)
            .field("portal_url", &self.portal_url)
            .field("now_ms", &self.now_ms)
            .field("http", &"<guarded>")
            .finish()
    }
}

#[async_trait]
pub trait PortalProvider: Send + Sync {
    fn id(&self) -> ProviderId;

    fn display_name(&self) -> &'static str;

    fn capabilities(&self) -> Capabilities;

    /// Decide from a probe observation whether this provider's portal is
    /// intercepting. This method must not send credentials.
    fn detect(&self, probe: &ProbeObservation, config: &ProviderConfig) -> DetectVerdict;

    /// Validate provider-specific configuration before it is saved.
    fn validate_config(&self, config: &ProviderConfig) -> Result<(), ConfigError>;

    /// Form metadata used by the UI; the backend validates again.
    fn settings_schema(&self) -> SettingsSchema;

    /// Rules the central guard must enforce for this configuration.
    fn guard_rules(&self, config: &ProviderConfig) -> GuardRules;

    /// One login attempt.
    ///
    /// Rules:
    /// - at most one credential-bearing request;
    /// - no retries, sleeps or unbounded loops;
    /// - never log or persist request/response bodies;
    /// - return a typed result for every outcome.
    async fn login(&self, ctx: &LoginContext, credentials: &Credentials) -> LoginResult;

    /// Optional explicit logout. Unsupported in v1 unless a provider proves it.
    async fn logout(&self, _ctx: &LoginContext) -> Result<(), ProviderError> {
        Err(ProviderError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_guard_rules_are_tight() {
        let rules = GuardRules::http("192.0.2.1", 8090, "/login.xml");
        assert_eq!(rules.allowed_schemes, vec!["http"]);
        assert_eq!(rules.allowed_hosts, vec!["192.0.2.1"]);
        assert_eq!(rules.allowed_ports, vec![8090]);
        assert!(rules.require_private_ipv4_for_http);
    }

    #[test]
    fn login_results_are_distinct() {
        assert_ne!(LoginResult::Success, LoginResult::AlreadyAuthenticated);
        assert_ne!(
            LoginResult::InvalidCredentials,
            LoginResult::Transient(TransientReason::Timeout)
        );
    }

    #[test]
    fn safe_http_rules_pass_the_hard_rule_check() {
        let rules = GuardRules::http("192.0.2.1", 8090, "/login.xml");
        assert!(rules.hard_rule_violations().is_empty());
    }

    #[test]
    fn weakened_provider_rules_are_reported() {
        let rules = GuardRules {
            allowed_schemes: vec!["http".to_string(), "ftp".to_string()],
            allowed_hosts: vec!["*".to_string()],
            allowed_ports: vec![0],
            allowed_path_prefixes: vec!["../etc/passwd".to_string()],
            require_private_ipv4_for_http: false,
        };

        let violations = rules.hard_rule_violations();
        assert!(violations.len() >= 5, "{violations:?}");
    }

    #[test]
    fn provider_selection_never_auto_picks_between_two_matches() {
        let sophos = ProviderId::new("sophos").expect("valid id");
        let other = ProviderId::new("other").expect("valid id");

        assert_eq!(
            select_detected_provider([
                (sophos.clone(), DetectVerdict::Match),
                (other.clone(), DetectVerdict::Match),
            ]),
            ProviderSelection::Multiple(vec![other, sophos])
        );

        assert_eq!(
            select_detected_provider([(
                ProviderId::new("sophos").expect("valid id"),
                DetectVerdict::Match
            )]),
            ProviderSelection::One(ProviderId::new("sophos").expect("valid id"))
        );

        assert_eq!(
            select_detected_provider([(
                ProviderId::new("sophos").expect("valid id"),
                DetectVerdict::Unsure
            )]),
            ProviderSelection::None
        );
    }
}
