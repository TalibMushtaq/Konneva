//! Replay shared conformance scenarios against the Rust reducer.
//!
//! Scenarios live in `docs/conformance/` and are intended to be shared with the
//! future Android app. They contain no real credentials or portal data.

use std::path::PathBuf;

use konneva_provider_api::{LoginResult, TransientReason};
use konneva_state::{AppState, Effect, Event, StateMachine, WifiEvent};
use konneva_types::{ProbeClass, Profile, ProviderId, SafeMsg, WifiSnapshot};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Scenario {
    name: String,
    profile: Profile,
    #[serde(default)]
    profiles: Vec<Profile>,
    #[serde(default)]
    providers: Option<Vec<String>>,
    events: Vec<ScenarioEvent>,
    expect: Expect,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(tag = "type")]
enum ScenarioEvent {
    UserStart,
    UserStop,
    UserLoginNow,
    WifiAvailable {
        ssid: String,
        gateway: String,
        #[serde(default)]
        vpn_active: bool,
    },
    WifiDisconnected,
    ProbeResult {
        result: String,
    },
    ProbeTimerFired,
    PreflightFailed {
        message: String,
    },
    LoginResult {
        result: String,
    },
    RetryTimerFired,
    CredentialsChanged,
    Resume,
    Shutdown,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Expect {
    final_state: String,
    login_effects_emitted: usize,
    #[serde(default)]
    probe_effects_emitted: usize,
}

fn scenario_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../docs/conformance")
}

fn parse_probe_class(value: &str) -> ProbeClass {
    match value {
        "Internet" => ProbeClass::Internet,
        "PortalIntercept" => ProbeClass::PortalIntercept,
        "NoInternet" => ProbeClass::NoInternet,
        "Unknown" => ProbeClass::Unknown,
        other => panic!("unknown probe result: {other}"),
    }
}

fn parse_login_result(value: &str) -> LoginResult {
    match value {
        "Success" => LoginResult::Success,
        "AlreadyAuthenticated" => LoginResult::AlreadyAuthenticated,
        "InvalidCredentials" => LoginResult::InvalidCredentials,
        "SessionLimitReached" => LoginResult::SessionLimitReached,
        "Transient" => LoginResult::Transient(TransientReason::Timeout),
        "Unexpected" => LoginResult::Unexpected(SafeMsg::new("unexpected")),
        other => panic!("unknown login result: {other}"),
    }
}

fn snapshot(ssid: &str, gateway: &str) -> WifiSnapshot {
    WifiSnapshot {
        ssid: Some(ssid.to_string()),
        ipv4: Some("192.0.2.10".parse().expect("valid IPv4")),
        gateway: Some(gateway.parse().expect("valid gateway")),
        interface: "wlan0".to_string(),
        is_default_route: true,
        vpn_active: false,
    }
}

fn snapshot_with_vpn(ssid: &str, gateway: &str, vpn_active: bool) -> WifiSnapshot {
    let mut snapshot = snapshot(ssid, gateway);
    snapshot.vpn_active = vpn_active;
    snapshot
}

fn to_event(event: ScenarioEvent) -> Event {
    match event {
        ScenarioEvent::UserStart => Event::UserStart,
        ScenarioEvent::UserStop => Event::UserStop,
        ScenarioEvent::UserLoginNow => Event::UserLoginNow,
        ScenarioEvent::WifiAvailable {
            ssid,
            gateway,
            vpn_active,
        } => Event::WifiChanged(WifiEvent::Changed(snapshot_with_vpn(
            &ssid, &gateway, vpn_active,
        ))),
        ScenarioEvent::WifiDisconnected => Event::WifiChanged(WifiEvent::Disconnected),
        ScenarioEvent::ProbeResult { result } => Event::ProbeFinished(parse_probe_class(&result)),
        ScenarioEvent::ProbeTimerFired => Event::ProbeTimerFired,
        ScenarioEvent::PreflightFailed { message } => Event::PreflightFailed(SafeMsg::new(message)),
        ScenarioEvent::LoginResult { result } => Event::LoginFinished(parse_login_result(&result)),
        ScenarioEvent::RetryTimerFired => Event::RetryTimerFired,
        ScenarioEvent::CredentialsChanged => Event::CredentialsChanged,
        ScenarioEvent::Resume => Event::Resume,
        ScenarioEvent::Shutdown => Event::Shutdown,
    }
}

fn state_name(state: &AppState) -> &'static str {
    match state {
        AppState::Stopped => "Stopped",
        AppState::Disconnected => "Disconnected",
        AppState::ForeignNetwork { .. } => "ForeignNetwork",
        AppState::NeedsSetup { .. } => "NeedsSetup",
        AppState::Probing { .. } => "Probing",
        AppState::PortalDetected { .. } => "PortalDetected",
        AppState::Authenticating { .. } => "Authenticating",
        AppState::Connected { .. } => "Connected",
        AppState::AuthFailed { .. } => "AuthFailed",
        AppState::Backoff { .. } => "Backoff",
        AppState::Error { .. } => "Error",
    }
}

fn run_scenario(scenario: &Scenario) {
    let profiles = if scenario.profiles.is_empty() {
        vec![scenario.profile.clone()]
    } else {
        scenario.profiles.clone()
    };
    let mut machine = match &scenario.providers {
        Some(ids) => StateMachine::with_providers(
            profiles,
            ids.iter()
                .map(|id| ProviderId::new(id).expect("valid provider id"))
                .collect(),
        ),
        None => StateMachine::new(profiles),
    };

    // Scenarios describe a monitoring session. The start is not counted.
    let _ = machine.reduce(Event::UserStart);

    let mut login_effects = 0;
    let mut probe_effects = 0;

    for event in &scenario.events {
        let effects = machine.reduce(to_event(event.clone()));
        for effect in &effects {
            match effect {
                Effect::Login { .. } => login_effects += 1,
                Effect::Probe { .. } => probe_effects += 1,
                _ => {}
            }
        }
    }

    assert_eq!(
        state_name(machine.state()),
        scenario.expect.final_state,
        "scenario {} ended in the wrong state",
        scenario.name
    );
    assert_eq!(
        login_effects, scenario.expect.login_effects_emitted,
        "scenario {} emitted the wrong number of login effects",
        scenario.name
    );
    assert_eq!(
        probe_effects, scenario.expect.probe_effects_emitted,
        "scenario {} emitted the wrong number of probe effects",
        scenario.name
    );
}

#[test]
fn shared_conformance_scenarios_pass() {
    let dir = scenario_dir();
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    entries.sort();

    assert!(!entries.is_empty(), "no conformance scenarios found");

    for path in entries {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let scenario: Scenario = serde_json::from_str(&text)
            .unwrap_or_else(|error| panic!("cannot parse {}: {error}", path.display()));
        run_scenario(&scenario);
    }
}
