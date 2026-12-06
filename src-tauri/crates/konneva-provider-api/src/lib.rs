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
}
