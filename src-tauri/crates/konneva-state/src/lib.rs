#![forbid(unsafe_code)]

//! Vendor-neutral Konneva state machine.
//!
//! This crate is pure: no OS calls, no HTTP client, no vault, no UI. Events go
//! in; state and effects come out. The supervisor is responsible for running
//! the effects and feeding results back as events.

use konneva_provider_api::{LoginResult, TransientReason};
use konneva_types::{KeyringStatus, ProbeClass, Profile, SafeMsg, WifiSnapshot};

pub const MIN_RECHECK_SECONDS: u64 = 30;
pub const MAX_RECHECK_SECONDS: u64 = 3600;
pub const MIN_ATTEMPT_SPACING_MS: u64 = 10_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupReason {
    NoProfile,
    AmbiguousProfile,
    MissingProvider,
    MissingCredentials,
    KeyringLocked,
    KeyringUnavailable,
    KeyringError,
    NetworkUnavailable,
    ProviderUnsure,
    MultipleProviders,
    GatewayMismatch,
    UnsupportedPlatform,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthFailure {
    InvalidCredentials,
    SessionLimitReached,
    AccountBlocked(SafeMsg),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppState {
    Stopped,
    Disconnected,
    ForeignNetwork {
        ssid: Option<String>,
    },
    NeedsSetup {
        reason: SetupReason,
    },
    Probing {
        profile_id: String,
    },
    PortalDetected {
        profile_id: String,
    },
    Authenticating {
        profile_id: String,
    },
    Connected {
        profile_id: String,
    },
    AuthFailed {
        profile_id: String,
        failure: AuthFailure,
    },
    Backoff {
        profile_id: String,
        attempt: u32,
        reason: TransientReason,
    },
    Error {
        profile_id: Option<String>,
        message: SafeMsg,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayState {
    Connected,
    AuthRequired,
    Authenticating,
    Checking,
    Disconnected,
    Stopped,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WifiEvent {
    Changed(WifiSnapshot),
    Disconnected,
    Unavailable(SafeMsg),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    UserStart,
    UserStop,
    UserLoginNow,
    WifiChanged(WifiEvent),
    ProbeFinished(ProbeClass),
    LoginFinished(LoginResult),
    RetryTimerFired,
    CredentialsChanged,
    ProfilesChanged(Vec<Profile>),
    KeyringStatusChanged(KeyringStatus),
    Resume,
    Shutdown,
    SetupRequired(SetupReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    StartMonitor,
    StopMonitor,
    Probe { profile_id: String },
    Login { profile_id: String },
    CancelInFlight,
    ScheduleRetry { delay_ms: u64 },
    CancelRetry,
    ScheduleProbe { delay_ms: u64 },
    TrayState(TrayState),
    Notify(SafeMsg),
    Log { level: LogLevel, message: SafeMsg },
    RequestCredentials { profile_id: String },
    RequestSetup { reason: SetupReason },
}

#[derive(Debug)]
pub struct StateMachine {
    state: AppState,
    profiles: Vec<Profile>,
    active_profile: Option<Profile>,
    monitoring: bool,
    probe_in_flight: bool,
    login_in_flight: bool,
    attempt: u32,
    last_wifi: Option<WifiSnapshot>,
    allow_auto_login: bool,
    keyring: KeyringStatus,
}

impl StateMachine {
    pub fn new(profiles: Vec<Profile>) -> Self {
        Self {
            state: AppState::Stopped,
            profiles,
            active_profile: None,
            monitoring: false,
            probe_in_flight: false,
            login_in_flight: false,
            attempt: 0,
            last_wifi: None,
            allow_auto_login: true,
            keyring: KeyringStatus::Ok,
        }
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    pub fn active_profile(&self) -> Option<&Profile> {
        self.active_profile.as_ref()
    }

    pub fn is_monitoring(&self) -> bool {
        self.monitoring
    }

    pub fn login_in_flight(&self) -> bool {
        self.login_in_flight
    }

    pub fn probe_in_flight(&self) -> bool {
        self.probe_in_flight
    }

    pub fn attempt(&self) -> u32 {
        self.attempt
    }

    pub fn reduce(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::UserStart => self.on_start(),
            Event::UserStop | Event::Shutdown => self.on_stop(),
            Event::UserLoginNow => self.on_login_now(),
            Event::WifiChanged(event) => self.on_wifi(event),
            Event::ProbeFinished(result) => self.on_probe_finished(result),
            Event::LoginFinished(result) => self.on_login_finished(result),
            Event::RetryTimerFired => self.on_retry_timer(),
            Event::CredentialsChanged => self.on_credentials_changed(),
            Event::ProfilesChanged(profiles) => self.on_profiles_changed(profiles),
            Event::KeyringStatusChanged(status) => self.on_keyring_status(status),
            Event::Resume => self.on_resume(),
            Event::SetupRequired(reason) => self.setup(reason),
        }
    }

    fn on_start(&mut self) -> Vec<Effect> {
        if self.monitoring {
            return Vec::new();
        }

        self.monitoring = true;
        self.allow_auto_login = true;
        self.attempt = 0;

        let mut effects = vec![Effect::StartMonitor, Effect::TrayState(TrayState::Checking)];

        match self.last_wifi.clone() {
            Some(snapshot) => effects.extend(self.on_wifi(WifiEvent::Changed(snapshot))),
            None => {
                self.state = AppState::Disconnected;
                effects.push(Effect::TrayState(TrayState::Disconnected));
            }
        }

        effects
    }

    fn on_stop(&mut self) -> Vec<Effect> {
        self.monitoring = false;
        self.probe_in_flight = false;
        self.login_in_flight = false;
        self.attempt = 0;
        self.active_profile = None;
        self.state = AppState::Stopped;

        vec![
            Effect::CancelInFlight,
            Effect::CancelRetry,
            Effect::StopMonitor,
            Effect::TrayState(TrayState::Stopped),
        ]
    }

    fn on_login_now(&mut self) -> Vec<Effect> {
        if !self.monitoring {
            return Vec::new();
        }

        self.allow_auto_login = true;
        self.attempt = 0;

        if let Some(profile) = self.active_profile.clone() {
            self.probe_in_flight = false;
            let mut effects = vec![Effect::CancelInFlight, Effect::CancelRetry];
            effects.extend(self.begin_probe(&profile));
            effects
        } else if self.last_wifi.is_some() {
            self.refresh_from_last_wifi()
        } else {
            self.setup(SetupReason::NoProfile)
        }
    }

    fn on_wifi(&mut self, event: WifiEvent) -> Vec<Effect> {
        if !self.monitoring {
            return Vec::new();
        }

        match event {
            WifiEvent::Disconnected => {
                self.active_profile = None;
                self.last_wifi = None;
                self.probe_in_flight = false;
                self.login_in_flight = false;
                self.attempt = 0;
                self.state = AppState::Disconnected;

                vec![
                    Effect::CancelInFlight,
                    Effect::CancelRetry,
                    Effect::TrayState(TrayState::Disconnected),
                ]
            }
            WifiEvent::Unavailable(message) => {
                self.last_wifi = None;
                self.active_profile = None;
                self.probe_in_flight = false;
                self.login_in_flight = false;
                self.state = AppState::NeedsSetup {
                    reason: SetupReason::NetworkUnavailable,
                };

                vec![
                    Effect::CancelInFlight,
                    Effect::CancelRetry,
                    Effect::TrayState(TrayState::Error),
                    Effect::RequestSetup {
                        reason: SetupReason::NetworkUnavailable,
                    },
                    Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new(format!("network unavailable: {message}")),
                    },
                ]
            }
            WifiEvent::Changed(snapshot) => {
                self.last_wifi = Some(snapshot.clone());

                let Some(ssid) = snapshot.ssid.as_deref().filter(|ssid| !ssid.is_empty()) else {
                    self.active_profile = None;
                    self.probe_in_flight = false;
                    self.login_in_flight = false;
                    self.state = AppState::Disconnected;
                    return vec![
                        Effect::CancelInFlight,
                        Effect::CancelRetry,
                        Effect::TrayState(TrayState::Disconnected),
                    ];
                };

                match self.profile_for_ssid(ssid) {
                    Ok(Some(profile)) => {
                        let changed = self
                            .active_profile
                            .as_ref()
                            .map(|active| active.id.as_str())
                            != Some(profile.id.as_str());

                        if changed {
                            self.allow_auto_login = true;
                            self.attempt = 0;
                        }

                        self.active_profile = Some(profile.clone());
                        self.probe_in_flight = false;
                        self.login_in_flight = false;

                        let mut effects = vec![Effect::CancelInFlight, Effect::CancelRetry];
                        effects.extend(self.begin_probe(&profile));
                        effects
                    }
                    Ok(None) => {
                        self.active_profile = None;
                        self.probe_in_flight = false;
                        self.login_in_flight = false;
                        self.state = AppState::ForeignNetwork {
                            ssid: Some(ssid.to_string()),
                        };

                        vec![
                            Effect::CancelInFlight,
                            Effect::CancelRetry,
                            Effect::TrayState(TrayState::Disconnected),
                        ]
                    }
                    Err(reason) => {
                        self.active_profile = None;
                        self.setup(reason)
                    }
                }
            }
        }
    }

    fn on_probe_finished(&mut self, result: ProbeClass) -> Vec<Effect> {
        if !matches!(&self.state, AppState::Probing { .. }) {
            return Vec::new();
        }

        self.probe_in_flight = false;

        let Some(profile) = self.active_profile.clone() else {
            return Vec::new();
        };

        match result {
            ProbeClass::Internet => {
                self.state = AppState::Connected {
                    profile_id: profile.id.clone(),
                };
                self.attempt = 0;
                self.allow_auto_login = true;

                vec![
                    Effect::TrayState(TrayState::Connected),
                    Effect::ScheduleProbe {
                        delay_ms: recheck_ms(&profile),
                    },
                    Effect::Log {
                        level: LogLevel::Info,
                        message: SafeMsg::new("internet available"),
                    },
                ]
            }
            ProbeClass::PortalIntercept => {
                self.state = AppState::PortalDetected {
                    profile_id: profile.id.clone(),
                };

                let mut effects = vec![Effect::TrayState(TrayState::AuthRequired)];

                if self.allow_auto_login {
                    effects.extend(self.begin_login(&profile));
                } else {
                    effects.push(Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new(
                            "portal detected; automatic login paused until credentials change or user action",
                        ),
                    });
                }

                effects
            }
            ProbeClass::NoInternet => {
                self.attempt = self.attempt.saturating_add(1);
                let delay = backoff_ms(self.attempt);
                self.state = AppState::Backoff {
                    profile_id: profile.id.clone(),
                    attempt: self.attempt,
                    reason: TransientReason::Connect,
                };

                vec![
                    Effect::TrayState(TrayState::Error),
                    Effect::ScheduleProbe { delay_ms: delay },
                    Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new("no internet; retrying probe with backoff"),
                    },
                ]
            }
            ProbeClass::Unknown => {
                self.state = AppState::Error {
                    profile_id: Some(profile.id.clone()),
                    message: SafeMsg::new("unexpected probe result"),
                };
                self.allow_auto_login = false;

                vec![
                    Effect::TrayState(TrayState::Error),
                    Effect::ScheduleProbe { delay_ms: 300_000 },
                    Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new("unexpected probe result; backing off"),
                    },
                ]
            }
        }
    }

    fn on_login_finished(&mut self, result: LoginResult) -> Vec<Effect> {
        if !self.login_in_flight {
            return Vec::new();
        }
        self.login_in_flight = false;

        let Some(profile) = self.active_profile.clone() else {
            return Vec::new();
        };

        match result {
            LoginResult::Success | LoginResult::AlreadyAuthenticated => {
                self.state = AppState::Connected {
                    profile_id: profile.id.clone(),
                };
                self.attempt = 0;
                self.allow_auto_login = true;

                vec![
                    Effect::TrayState(TrayState::Connected),
                    Effect::ScheduleProbe {
                        delay_ms: recheck_ms(&profile),
                    },
                    Effect::Log {
                        level: LogLevel::Info,
                        message: SafeMsg::new("login succeeded"),
                    },
                ]
            }
            LoginResult::InvalidCredentials => {
                self.state = AppState::AuthFailed {
                    profile_id: profile.id.clone(),
                    failure: AuthFailure::InvalidCredentials,
                };
                self.allow_auto_login = false;

                vec![
                    Effect::TrayState(TrayState::Error),
                    Effect::Notify(SafeMsg::new(
                        "The portal rejected the saved credentials. Konneva will not retry automatically.",
                    )),
                    Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new(
                            "portal rejected credentials; automatic login paused",
                        ),
                    },
                ]
            }
            LoginResult::SessionLimitReached => {
                self.state = AppState::AuthFailed {
                    profile_id: profile.id.clone(),
                    failure: AuthFailure::SessionLimitReached,
                };
                self.allow_auto_login = false;

                vec![
                    Effect::TrayState(TrayState::Error),
                    Effect::Notify(SafeMsg::new(
                        "The portal says the login limit is reached. Sign out another device or contact IT.",
                    )),
                    Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new("portal login limit reached"),
                    },
                ]
            }
            LoginResult::AccountBlocked(message) => {
                self.state = AppState::AuthFailed {
                    profile_id: profile.id.clone(),
                    failure: AuthFailure::AccountBlocked(message),
                };
                self.allow_auto_login = false;

                vec![
                    Effect::TrayState(TrayState::Error),
                    Effect::Notify(SafeMsg::new(
                        "The portal says this account is blocked or over its usage limit.",
                    )),
                    Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new("portal account blocked or usage limit reached"),
                    },
                ]
            }
            LoginResult::Transient(reason) => {
                self.attempt = self.attempt.saturating_add(1);
                let delay = backoff_ms(self.attempt);
                self.state = AppState::Backoff {
                    profile_id: profile.id.clone(),
                    attempt: self.attempt,
                    reason,
                };

                vec![
                    Effect::TrayState(TrayState::Error),
                    Effect::ScheduleRetry { delay_ms: delay },
                    Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new(format!("transient login failure: {reason:?}")),
                    },
                ]
            }
            LoginResult::Unexpected(message) => {
                self.state = AppState::Error {
                    profile_id: Some(profile.id.clone()),
                    message: message.clone(),
                };
                self.allow_auto_login = false;

                vec![
                    Effect::TrayState(TrayState::Error),
                    Effect::Notify(SafeMsg::new(
                        "The portal returned an unexpected response. Konneva stopped retrying automatically.",
                    )),
                    Effect::Log {
                        level: LogLevel::Warn,
                        message,
                    },
                ]
            }
        }
    }

    fn on_retry_timer(&mut self) -> Vec<Effect> {
        if !matches!(&self.state, AppState::Backoff { .. }) {
            return Vec::new();
        }

        let Some(profile) = self.active_profile.clone() else {
            return Vec::new();
        };

        self.probe_in_flight = false;
        self.begin_probe(&profile)
    }

    fn on_credentials_changed(&mut self) -> Vec<Effect> {
        if !self.monitoring {
            return Vec::new();
        }

        self.allow_auto_login = true;
        self.attempt = 0;

        let mut effects = vec![Effect::CancelInFlight, Effect::CancelRetry];

        if let Some(profile) = self.active_profile.clone() {
            self.probe_in_flight = false;
            effects.extend(self.begin_probe(&profile));
        } else {
            effects.extend(self.refresh_from_last_wifi());
        }

        effects
    }

    fn on_profiles_changed(&mut self, profiles: Vec<Profile>) -> Vec<Effect> {
        self.profiles = profiles;
        self.active_profile = None;
        self.probe_in_flight = false;
        self.login_in_flight = false;
        self.attempt = 0;
        self.allow_auto_login = true;

        let mut effects = vec![Effect::CancelInFlight, Effect::CancelRetry];

        if self.monitoring {
            effects.extend(self.refresh_from_last_wifi());
        } else {
            self.state = AppState::Stopped;
        }

        effects
    }

    fn on_keyring_status(&mut self, status: KeyringStatus) -> Vec<Effect> {
        self.keyring = status.clone();

        if !self.monitoring {
            return Vec::new();
        }

        match status {
            KeyringStatus::Ok => {
                let was_keyring_setup = matches!(
                    &self.state,
                    AppState::NeedsSetup {
                        reason: SetupReason::KeyringLocked
                            | SetupReason::KeyringUnavailable
                            | SetupReason::KeyringError
                    }
                );

                if was_keyring_setup {
                    let mut effects = vec![Effect::CancelInFlight, Effect::CancelRetry];
                    effects.extend(self.refresh_from_last_wifi());
                    effects
                } else {
                    Vec::new()
                }
            }
            KeyringStatus::Locked => self.setup(SetupReason::KeyringLocked),
            KeyringStatus::Unavailable => self.setup(SetupReason::KeyringUnavailable),
            KeyringStatus::Error(message) => {
                let mut effects = self.setup(SetupReason::KeyringError);
                effects.push(Effect::Log {
                    level: LogLevel::Warn,
                    message,
                });
                effects
            }
        }
    }

    fn on_resume(&mut self) -> Vec<Effect> {
        if !self.monitoring {
            return Vec::new();
        }

        self.attempt = 0;
        let mut effects = vec![Effect::CancelInFlight, Effect::CancelRetry];
        effects.extend(self.refresh_from_last_wifi());
        effects
    }

    fn refresh_from_last_wifi(&mut self) -> Vec<Effect> {
        match self.last_wifi.clone() {
            Some(snapshot) => self.on_wifi(WifiEvent::Changed(snapshot)),
            None => {
                self.state = AppState::Disconnected;
                vec![Effect::TrayState(TrayState::Disconnected)]
            }
        }
    }

    fn profile_for_ssid(&self, ssid: &str) -> Result<Option<Profile>, SetupReason> {
        let mut matches = self
            .profiles
            .iter()
            .filter(|profile| profile.matches_ssid(ssid));
        let first = matches.next().cloned();

        if matches.next().is_some() {
            return Err(SetupReason::AmbiguousProfile);
        }

        Ok(first)
    }

    fn begin_probe(&mut self, profile: &Profile) -> Vec<Effect> {
        self.probe_in_flight = true;
        self.login_in_flight = false;
        self.state = AppState::Probing {
            profile_id: profile.id.clone(),
        };

        vec![
            Effect::Probe {
                profile_id: profile.id.clone(),
            },
            Effect::TrayState(TrayState::Checking),
        ]
    }

    fn begin_login(&mut self, profile: &Profile) -> Vec<Effect> {
        if self.login_in_flight {
            return Vec::new();
        }

        self.login_in_flight = true;
        self.state = AppState::Authenticating {
            profile_id: profile.id.clone(),
        };

        vec![
            Effect::Login {
                profile_id: profile.id.clone(),
            },
            Effect::TrayState(TrayState::Authenticating),
        ]
    }

    fn setup(&mut self, reason: SetupReason) -> Vec<Effect> {
        self.state = AppState::NeedsSetup {
            reason: reason.clone(),
        };
        self.probe_in_flight = false;
        self.login_in_flight = false;
        self.attempt = 0;

        vec![
            Effect::CancelInFlight,
            Effect::CancelRetry,
            Effect::TrayState(TrayState::Error),
            Effect::RequestSetup { reason },
            Effect::Log {
                level: LogLevel::Warn,
                message: SafeMsg::new("Konneva needs setup"),
            },
        ]
    }
}

fn recheck_ms(profile: &Profile) -> u64 {
    profile
        .recheck_seconds
        .clamp(MIN_RECHECK_SECONDS, MAX_RECHECK_SECONDS)
        * 1000
}

/// Bounded exponential backoff. Jitter is applied by the supervisor.
pub fn backoff_ms(attempt: u32) -> u64 {
    const BASE: [u64; 5] = [10_000, 30_000, 120_000, 300_000, 600_000];
    BASE[(attempt.saturating_sub(1) as usize).min(BASE.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use konneva_provider_api::{LoginResult, TransientReason};
    use konneva_types::{CredRef, KeyringStatus, ProbeClass, ProviderConfig, ProviderId};
    use proptest::prelude::*;

    fn profile() -> Profile {
        Profile {
            id: "college".to_string(),
            name: "College Wi-Fi".to_string(),
            ssid: "COLLEGE_SSID".to_string(),
            provider: ProviderId::new("sophos").expect("valid provider id"),
            provider_config: ProviderConfig::default(),
            credential_ref: CredRef::new("college").expect("valid credential ref"),
            recheck_seconds: 60,
            enabled: true,
        }
    }

    fn snapshot(ssid: &str) -> WifiSnapshot {
        WifiSnapshot {
            ssid: Some(ssid.to_string()),
            ipv4: Some("192.0.2.10".parse().expect("valid IPv4")),
            gateway: Some("192.0.2.1".parse().expect("valid IPv4")),
            interface: "wlan0".to_string(),
            is_default_route: true,
        }
    }

    fn machine() -> StateMachine {
        StateMachine::new(vec![profile()])
    }

    fn start_and_connect(machine: &mut StateMachine) {
        machine.reduce(Event::UserStart);
        machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot(
            "COLLEGE_SSID",
        ))));
    }

    fn reach_portal(machine: &mut StateMachine) -> Vec<Effect> {
        start_and_connect(machine);
        machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept))
    }

    fn count_login(effects: &[Effect]) -> usize {
        effects
            .iter()
            .filter(|effect| matches!(effect, Effect::Login { .. }))
            .count()
    }

    fn has_probe(effects: &[Effect]) -> bool {
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::Probe { .. }))
    }

    #[test]
    fn internet_connects_without_login() {
        let mut machine = machine();
        start_and_connect(&mut machine);

        let effects = machine.reduce(Event::ProbeFinished(ProbeClass::Internet));

        assert!(matches!(
            machine.state(),
            AppState::Connected { profile_id } if profile_id == "college"
        ));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn portal_triggers_exactly_one_login() {
        let mut machine = machine();
        let effects = reach_portal(&mut machine);

        assert_eq!(count_login(&effects), 1);
        assert!(machine.login_in_flight());
        assert!(matches!(machine.state(), AppState::Authenticating { .. }));
    }

    #[test]
    fn duplicate_portal_result_does_not_start_second_login() {
        let mut machine = machine();
        reach_portal(&mut machine);

        let effects = machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));

        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn invalid_credentials_never_retry_automatically() {
        let mut machine = machine();
        reach_portal(&mut machine);

        let effects = machine.reduce(Event::LoginFinished(LoginResult::InvalidCredentials));
        assert_eq!(
            count_login(&effects),
            0,
            "the finish event must not start another login"
        );
        assert!(matches!(
            machine.state(),
            AppState::AuthFailed {
                failure: AuthFailure::InvalidCredentials,
                ..
            }
        ));

        let retry = machine.reduce(Event::RetryTimerFired);
        assert!(retry.is_empty());

        let portal = machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));
        assert_eq!(count_login(&portal), 0);
    }

    #[test]
    fn session_limit_never_retries_automatically() {
        let mut machine = machine();
        reach_portal(&mut machine);

        machine.reduce(Event::LoginFinished(LoginResult::SessionLimitReached));
        assert!(matches!(
            machine.state(),
            AppState::AuthFailed {
                failure: AuthFailure::SessionLimitReached,
                ..
            }
        ));

        let retry = machine.reduce(Event::RetryTimerFired);
        assert!(retry.is_empty());
    }

    #[test]
    fn transient_failure_schedules_bounded_retry_then_probes() {
        let mut machine = machine();
        reach_portal(&mut machine);

        let effects = machine.reduce(Event::LoginFinished(LoginResult::Transient(
            TransientReason::Timeout,
        )));

        assert!(matches!(
            machine.state(),
            AppState::Backoff { attempt: 1, .. }
        ));
        assert!(effects.iter().any(|effect| matches!(
            effect,
            Effect::ScheduleRetry { delay_ms } if *delay_ms == 10_000
        )));

        let effects = machine.reduce(Event::RetryTimerFired);
        assert!(has_probe(&effects));
        assert!(matches!(machine.state(), AppState::Probing { .. }));
    }

    #[test]
    fn foreign_ssid_never_probes_or_logs_in() {
        let mut machine = machine();
        machine.reduce(Event::UserStart);

        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot(
            "OTHER_SSID",
        ))));

        assert!(matches!(machine.state(), AppState::ForeignNetwork { .. }));
        assert_eq!(count_login(&effects), 0);
        assert!(!has_probe(&effects));
    }

    #[test]
    fn stop_cancels_and_blocks_further_events() {
        let mut machine = machine();
        reach_portal(&mut machine);

        let effects = machine.reduce(Event::UserStop);
        assert!(matches!(machine.state(), AppState::Stopped));
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::CancelInFlight))
        );
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::StopMonitor))
        );

        let after = machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));
        assert!(after.is_empty());
        assert!(!machine.login_in_flight());
    }

    #[test]
    fn user_login_now_after_failure_reprobes_and_allows_one_login() {
        let mut machine = machine();
        reach_portal(&mut machine);
        machine.reduce(Event::LoginFinished(LoginResult::InvalidCredentials));

        let effects = machine.reduce(Event::UserLoginNow);
        assert!(has_probe(&effects));
        assert!(matches!(machine.state(), AppState::Probing { .. }));

        let portal = machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));
        assert_eq!(count_login(&portal), 1);
    }

    #[test]
    fn credentials_changed_reprobes() {
        let mut machine = machine();
        reach_portal(&mut machine);
        machine.reduce(Event::LoginFinished(LoginResult::InvalidCredentials));

        let effects = machine.reduce(Event::CredentialsChanged);
        assert!(has_probe(&effects));
        assert!(matches!(machine.state(), AppState::Probing { .. }));
    }

    #[test]
    fn keyring_locked_requires_setup_and_recovers_when_unlocked() {
        let mut machine = machine();
        start_and_connect(&mut machine);

        let effects = machine.reduce(Event::KeyringStatusChanged(KeyringStatus::Locked));
        assert!(matches!(
            machine.state(),
            AppState::NeedsSetup {
                reason: SetupReason::KeyringLocked
            }
        ));
        assert!(effects.iter().any(|effect| matches!(
            effect,
            Effect::RequestSetup {
                reason: SetupReason::KeyringLocked
            }
        )));

        let effects = machine.reduce(Event::KeyringStatusChanged(KeyringStatus::Ok));
        assert!(has_probe(&effects));
        assert!(matches!(machine.state(), AppState::Probing { .. }));
    }

    #[test]
    fn profiles_changed_reevaluates_last_wifi() {
        let mut machine = machine();
        start_and_connect(&mut machine);

        let effects = machine.reduce(Event::ProfilesChanged(Vec::new()));

        assert!(matches!(machine.state(), AppState::ForeignNetwork { .. }));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn backoff_is_bounded() {
        assert_eq!(backoff_ms(0), 10_000);
        assert_eq!(backoff_ms(1), 10_000);
        assert_eq!(backoff_ms(2), 30_000);
        assert_eq!(backoff_ms(3), 120_000);
        assert_eq!(backoff_ms(4), 300_000);
        assert_eq!(backoff_ms(5), 600_000);
        assert_eq!(backoff_ms(99), 600_000);
    }

    fn event_strategy() -> impl Strategy<Value = Event> {
        prop_oneof![
            Just(Event::UserStart),
            Just(Event::UserStop),
            Just(Event::UserLoginNow),
            Just(Event::WifiChanged(WifiEvent::Changed(snapshot(
                "COLLEGE_SSID"
            )))),
            Just(Event::WifiChanged(WifiEvent::Disconnected)),
            Just(Event::ProbeFinished(ProbeClass::Internet)),
            Just(Event::ProbeFinished(ProbeClass::PortalIntercept)),
            Just(Event::ProbeFinished(ProbeClass::NoInternet)),
            Just(Event::ProbeFinished(ProbeClass::Unknown)),
            Just(Event::LoginFinished(LoginResult::Success)),
            Just(Event::LoginFinished(LoginResult::AlreadyAuthenticated)),
            Just(Event::LoginFinished(LoginResult::InvalidCredentials)),
            Just(Event::LoginFinished(LoginResult::SessionLimitReached)),
            Just(Event::LoginFinished(LoginResult::Transient(
                TransientReason::Timeout
            ))),
            Just(Event::LoginFinished(LoginResult::Unexpected(SafeMsg::new(
                "unexpected"
            )))),
            Just(Event::RetryTimerFired),
            Just(Event::CredentialsChanged),
            Just(Event::KeyringStatusChanged(KeyringStatus::Ok)),
            Just(Event::KeyringStatusChanged(KeyringStatus::Locked)),
            Just(Event::KeyringStatusChanged(KeyringStatus::Unavailable)),
            Just(Event::Resume),
            Just(Event::Shutdown),
        ]
    }

    proptest! {
        #[test]
        fn reducer_never_double_logs_or_logs_from_forbidden_states(
            events in proptest::collection::vec(event_strategy(), 1..60)
        ) {
            let mut machine = machine();

            for event in events {
                let was_login_in_flight = machine.login_in_flight();
                let before_forbidden = matches!(
                    machine.state(),
                    AppState::Stopped
                        | AppState::Disconnected
                        | AppState::ForeignNetwork { .. }
                        | AppState::NeedsSetup { .. }
                        | AppState::AuthFailed { .. }
                        | AppState::Error { .. }
                );

                let effects = machine.reduce(event);
                let logins = effects.iter()
                    .filter(|effect| matches!(effect, Effect::Login { .. }))
                    .count();

                prop_assert!(logins <= 1, "at most one login per event");
                if logins > 0 {
                    prop_assert!(!was_login_in_flight, "no login while one is in flight");
                    prop_assert!(!before_forbidden, "no login from a forbidden state");
                }
            }
        }
    }
}
