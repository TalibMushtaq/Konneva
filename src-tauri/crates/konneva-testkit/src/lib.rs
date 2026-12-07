#![forbid(unsafe_code)]

//! Test-only builders and a fake [`PortalHttp`] transport.
//!
//! Keeping these helpers in one crate stops provider tests from inventing
//! slightly different snapshots and makes the "exactly one POST" assertion
//! reusable. Nothing here talks to a socket, so tests can never reach a real
//! portal by accident.

use std::collections::VecDeque;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use konneva_provider_api::{LoginContext, LoginResult, PortalHttp, PortalProvider};
use konneva_types::{
    Credentials, HttpError, HttpObservation, ProbeObservation, ProviderConfig, SecretForm,
    WifiSnapshot,
};
use url::Url;

/// A complete Wi-Fi snapshot with documentation-range addresses.
pub fn wifi_snapshot() -> WifiSnapshot {
    WifiSnapshot {
        ssid: Some("CampusNet".to_string()),
        ipv4: Some(Ipv4Addr::new(192, 0, 2, 20)),
        gateway: Some(Ipv4Addr::new(192, 0, 2, 1)),
        interface: "wlan0".to_string(),
        is_default_route: true,
        vpn_active: false,
    }
}

/// A captured-shape Sophos probe result pointing at the documentation portal.
pub fn sophos_probe() -> ProbeObservation {
    let url = Url::parse("http://192.0.2.1:8090/").expect("fixture URL is valid");
    ProbeObservation {
        requested_url: url.clone(),
        final_url: url,
        status: 200,
        headers: http::HeaderMap::new(),
        body_excerpt: b"<title>Sophos Web Appliance</title>".to_vec(),
        elapsed_ms: 12,
    }
}

/// Canned observations returned in order by [`RecordingHttp`].
#[derive(Clone, Default)]
pub struct RecordingHttp {
    state: Arc<Mutex<RecordingState>>,
}

#[derive(Default)]
struct RecordingState {
    responses: VecDeque<Result<HttpObservation, HttpError>>,
    calls: Vec<(String, Url)>,
}

impl RecordingHttp {
    /// Queue one response; calls drain the queue in order.
    pub fn with_response(self, response: HttpObservation) -> Self {
        self.state
            .lock()
            .expect("recording state is not poisoned")
            .responses
            .push_back(Ok(response));
        self
    }

    /// Queue one transport error.
    pub fn with_error(self, error: HttpError) -> Self {
        self.state
            .lock()
            .expect("recording state is not poisoned")
            .responses
            .push_back(Err(error));
        self
    }

    /// Calls made so far, as `(method, url)`.
    pub fn calls(&self) -> Vec<(String, Url)> {
        self.state
            .lock()
            .expect("recording state is not poisoned")
            .calls
            .clone()
    }

    /// Number of credential-bearing POSTs observed.
    pub fn post_count(&self) -> usize {
        self.calls()
            .iter()
            .filter(|(method, _)| method == "POST")
            .count()
    }

    fn next(&self, method: &str, url: Url) -> Result<HttpObservation, HttpError> {
        let mut state = self.state.lock().expect("recording state is not poisoned");
        state.calls.push((method.to_string(), url));
        state
            .responses
            .pop_front()
            .unwrap_or(Err(HttpError::Other("no canned response".into())))
    }
}

#[async_trait]
impl PortalHttp for RecordingHttp {
    async fn get(&self, url: Url) -> Result<HttpObservation, HttpError> {
        self.next("GET", url)
    }

    async fn post_form(&self, url: Url, _form: SecretForm) -> Result<HttpObservation, HttpError> {
        self.next("POST", url)
    }
}

/// Run the shared parts of the provider contract for one login attempt.
///
/// The helper asserts that the provider's guard rules cannot weaken the central
/// guard and that exactly one credential-bearing POST is made. Provider crates
/// still assert the expected [`LoginResult`] for their own fixtures.
pub async fn run_single_login_contract(
    provider: &dyn PortalProvider,
    config: ProviderConfig,
    snapshot: WifiSnapshot,
    portal_url: Url,
    now_ms: u64,
    credentials: &Credentials,
    response: HttpObservation,
) -> (LoginResult, RecordingHttp) {
    let violations = provider.guard_rules(&config).hard_rule_violations();
    assert!(
        violations.is_empty(),
        "provider guard rules weaken the hard rules: {violations:?}"
    );

    let http = RecordingHttp::default().with_response(response);
    let context = LoginContext {
        config,
        snapshot,
        portal_url,
        http: Arc::new(http.clone()),
        now_ms,
    };

    let result = provider.login(&context, credentials).await;
    assert_eq!(
        http.post_count(),
        1,
        "provider must make exactly one credential-bearing POST per login"
    );

    (result, http)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_uses_documentation_addresses() {
        let snapshot = wifi_snapshot();
        assert_eq!(snapshot.ipv4, Some(Ipv4Addr::new(192, 0, 2, 20)));
        assert_eq!(snapshot.gateway, Some(Ipv4Addr::new(192, 0, 2, 1)));
    }

    #[test]
    fn probe_matches_sophos_marker() {
        assert!(sophos_probe().body_text().contains("Sophos"));
    }
}
