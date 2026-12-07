#![forbid(unsafe_code)]

//! Vendor-neutral Konneva state machine.
//!
//! This crate is pure: no OS calls, no HTTP client, no vault, no UI. Events go
//! in; state and effects come out. The supervisor is responsible for running
//! the effects and feeding results back as events.

use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};

use konneva_provider_api::{LoginResult, ProviderSelection, TransientReason};
use konneva_types::{KeyringStatus, ProbeClass, Profile, ProviderId, SafeMsg, WifiSnapshot};

pub const MIN_RECHECK_SECONDS: u64 = 30;
pub const MAX_RECHECK_SECONDS: u64 = 3600;
pub const MIN_ATTEMPT_SPACING_MS: u64 = 10_000;

/// Convention from the profile schema: the portal host is also the gateway
/// expected for this network. Providers still validate the host themselves.
const PORTAL_HOST_KEY: &str = "portalHost";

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
    VpnActive,
    UnsupportedPlatform,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthFailure {
    InvalidCredentials,
    SessionLimitReached,
    AccountBlocked(SafeMsg),
    RateLimited(SafeMsg),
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
    ProbeTimerFired,
    PreflightFailed(SafeMsg),
    LoginFinished(LoginResult),
    LoginSuppressed(SafeMsg),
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
    Login { profile_id: String, retry: bool },
    CancelInFlight,
    ScheduleRetry { delay_ms: u64 },
    CancelRetry,
    ScheduleProbe { delay_ms: u64 },
    TrayState(TrayState),
    Notify(SafeMsg),
    Log { level: LogLevel, message: SafeMsg },
    RequestCredentials { profile_id: String },
    RequestSetup { reason: SetupReason },
    AdoptSsid { profile_id: String, ssid: String },
}

#[derive(Debug)]
pub struct StateMachine {
    state: AppState,
    profiles: Vec<Profile>,
    providers: Vec<ProviderId>,
    active_profile: Option<Profile>,
    monitoring: bool,
    probe_in_flight: bool,
    login_in_flight: bool,
    attempt: u32,
    last_wifi: Option<WifiSnapshot>,
    allow_auto_login: bool,
    failed_profile: Option<String>,
    keyring: KeyringStatus,
}

impl StateMachine {
    pub fn new(profiles: Vec<Profile>) -> Self {
        let mut providers: Vec<ProviderId> = Vec::new();
        for profile in &profiles {
            if !providers.contains(&profile.provider) {
                providers.push(profile.provider.clone());
            }
        }
        Self::with_providers(profiles, providers)
    }

    /// Build a reducer with the compiled-in provider IDs.
    ///
    /// A profile whose provider is absent yields `NeedsSetup(MissingProvider)`
    /// instead of silently falling through to another provider.
    pub fn with_providers(profiles: Vec<Profile>, providers: Vec<ProviderId>) -> Self {
        Self {
            state: AppState::Stopped,
            profiles,
            providers,
            active_profile: None,
            monitoring: false,
            probe_in_flight: false,
            login_in_flight: false,
            attempt: 0,
            last_wifi: None,
            allow_auto_login: true,
            failed_profile: None,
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

    pub fn last_wifi(&self) -> Option<&WifiSnapshot> {
        self.last_wifi.as_ref()
    }

    /// Whether the reducer would allow an automatic login on the next portal
    /// probe. Permanent failures clear this until credentials change, the user
    /// acts, or the network/profile changes.
    pub fn auto_login_allowed(&self) -> bool {
        self.allow_auto_login
    }

    pub fn reduce(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::UserStart => self.on_start(),
            Event::UserStop | Event::Shutdown => self.on_stop(),
            Event::UserLoginNow => self.on_login_now(),
            Event::WifiChanged(event) => self.on_wifi(event),
            Event::ProbeFinished(result) => self.on_probe_finished(result),
            Event::ProbeTimerFired => self.on_probe_timer(),
            Event::PreflightFailed(message) => self.on_preflight_failed(message),
            Event::LoginFinished(result) => self.on_login_finished(result),
            Event::LoginSuppressed(message) => self.on_login_suppressed(message),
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
        self.failed_profile = None;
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
        self.failed_profile = None;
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

                if snapshot.vpn_active {
                    self.active_profile = None;
                    self.probe_in_flight = false;
                    self.login_in_flight = false;
                    let mut effects = self.setup(SetupReason::VpnActive);
                    effects.push(Effect::Log {
                        level: LogLevel::Warn,
                        message: SafeMsg::new(
                            "VPN/WireGuard is active; refusing to send portal credentials",
                        ),
                    });
                    return effects;
                }

                match self.profile_for_snapshot(&snapshot) {
                    Ok(Some(matched)) => {
                        let mut profile = matched.profile;
                        let changed = self
                            .active_profile
                            .as_ref()
                            .map(|active| active.id.as_str())
                            != Some(profile.id.as_str());

                        if changed {
                            self.allow_auto_login =
                                self.failed_profile.as_deref() != Some(profile.id.as_str());
                            self.attempt = 0;
                        }

                        let mut effects = vec![Effect::CancelInFlight, Effect::CancelRetry];
                        if let Some(ssid) = matched.adopt_ssid {
                            // Keep the stored profile on the current band variant so
                            // the status view and the next check agree.
                            if let Some(stored) = self
                                .profiles
                                .iter_mut()
                                .find(|stored| stored.id == profile.id)
                            {
                                stored.ssid = ssid.clone();
                            }
                            profile.ssid = ssid.clone();
                            effects.push(Effect::AdoptSsid {
                                profile_id: profile.id.clone(),
                                ssid,
                            });
                        }
                        self.active_profile = Some(profile.clone());
                        self.probe_in_flight = false;
                        self.login_in_flight = false;

                        if matched.gateway_only {
                            effects.push(Effect::Log {
                                level: LogLevel::Warn,
                                message: SafeMsg::new(
                                    "SSID is unreadable; matched the profile by gateway only",
                                ),
                            });
                        }
                        effects.extend(self.begin_probe(&profile));
                        effects
                    }
                    Ok(None) => {
                        self.active_profile = None;
                        self.probe_in_flight = false;
                        self.login_in_flight = false;
                        self.state = AppState::ForeignNetwork {
                            ssid: snapshot.ssid.clone().filter(|ssid| !ssid.is_empty()),
                        };

                        vec![
                            Effect::CancelInFlight,
                            Effect::CancelRetry,
                            Effect::TrayState(TrayState::Disconnected),
                        ]
                    }
                    Err(reason) => {
                        self.active_profile = None;
                        self.probe_in_flight = false;
                        self.login_in_flight = false;
                        let mut effects = self.setup(reason.clone());
                        effects.push(Effect::Log {
                            level: LogLevel::Warn,
                            message: SafeMsg::new(format!(
                                "network identity check failed: {reason:?}"
                            )),
                        });
                        effects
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
                self.allow_auto_login = self.failed_profile.is_none();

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
                    let retry = self.attempt > 0;
                    effects.extend(self.begin_login(&profile, retry));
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
                self.failed_profile = Some(profile.id.clone());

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
                self.failed_profile = None;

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
                self.failed_profile = Some(profile.id.clone());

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
                self.failed_profile = Some(profile.id.clone());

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
                self.failed_profile = Some(profile.id.clone());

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
                let delay = login_retry_ms(self.attempt);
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
                self.attempt = self.attempt.saturating_add(1);
                // A freshly associated portal often answers the first request
                // before its session is ready. Retry twice after a short pause;
                // only pause automatic login if the response stays unreadable.
                if self.attempt <= 2 {
                    let delay = login_retry_ms(self.attempt);
                    self.state = AppState::Backoff {
                        profile_id: profile.id.clone(),
                        attempt: self.attempt,
                        reason: TransientReason::Http5xx,
                    };
                    vec![
                        Effect::TrayState(TrayState::Error),
                        Effect::ScheduleRetry { delay_ms: delay },
                        Effect::Log {
                            level: LogLevel::Warn,
                            message: SafeMsg::new(format!(
                                "unexpected login response; retrying: {message:?}"
                            )),
                        },
                    ]
                } else {
                    self.state = AppState::Error {
                        profile_id: Some(profile.id.clone()),
                        message: message.clone(),
                    };
                    self.allow_auto_login = false;
                    self.failed_profile = Some(profile.id.clone());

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
    }

    fn on_login_suppressed(&mut self, message: SafeMsg) -> Vec<Effect> {
        if !self.monitoring {
            return Vec::new();
        }

        let Some(profile) = self.active_profile.clone() else {
            return Vec::new();
        };

        self.login_in_flight = false;
        self.allow_auto_login = false;
        self.failed_profile = Some(profile.id.clone());
        self.state = AppState::AuthFailed {
            profile_id: profile.id,
            failure: AuthFailure::RateLimited(message.clone()),
        };

        vec![
            Effect::TrayState(TrayState::Error),
            Effect::Notify(message),
            Effect::Log {
                level: LogLevel::Warn,
                message: SafeMsg::new("automatic login paused by the rate limiter"),
            },
        ]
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

    fn on_probe_timer(&mut self) -> Vec<Effect> {
        if !self.monitoring
            || !matches!(
                &self.state,
                AppState::Connected { .. } | AppState::Backoff { .. } | AppState::Error { .. }
            )
        {
            return Vec::new();
        }

        self.probe_in_flight = false;
        match self.active_profile.clone() {
            Some(profile) => self.begin_probe(&profile),
            None => self.refresh_from_last_wifi(),
        }
    }

    fn on_preflight_failed(&mut self, message: SafeMsg) -> Vec<Effect> {
        if !self.monitoring {
            return Vec::new();
        }

        let mut effects = self.setup(SetupReason::NetworkUnavailable);
        effects.push(Effect::Notify(SafeMsg::new(
            "Could not reach the portal over Wi-Fi. Check the network and try again.",
        )));
        effects.push(Effect::Log {
            level: LogLevel::Warn,
            message: SafeMsg::new(format!("portal preflight failed: {message}")),
        });
        effects
    }

    fn on_credentials_changed(&mut self) -> Vec<Effect> {
        if !self.monitoring {
            return Vec::new();
        }

        self.allow_auto_login = true;
        self.failed_profile = None;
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
        self.failed_profile = None;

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

    fn profile_for_snapshot(
        &self,
        snapshot: &WifiSnapshot,
    ) -> Result<Option<ProfileMatch>, SetupReason> {
        match snapshot.ssid.as_deref().filter(|ssid| !ssid.is_empty()) {
            Some(ssid) => {
                let mut matches = self
                    .profiles
                    .iter()
                    .filter(|profile| profile.matches_ssid(ssid));
                let first = matches.next().cloned();

                if matches.next().is_some() {
                    return Err(SetupReason::AmbiguousProfile);
                }

                let Some(profile) = first else {
                    return Ok(None);
                };

                self.ensure_provider_available(&profile)?;

                // Plan rule: SSID matches the profile and the default gateway
                // matches the portal host. Some campuses hand out a different
                // gateway per connection; `useGateway` opts into using the
                // current private gateway while still requiring the SSID match.
                let expected = if portal_follows_gateway(&profile) {
                    snapshot.gateway
                } else {
                    profile_portal_host(&profile)
                };
                if let (Some(expected), Some(actual)) = (expected, snapshot.gateway) {
                    if expected != actual {
                        return Err(SetupReason::GatewayMismatch);
                    }
                } else if expected.is_some() && snapshot.gateway.is_none() {
                    return Err(SetupReason::GatewayMismatch);
                }

                Ok(Some(ProfileMatch {
                    adopt_ssid: (profile.ssid != ssid).then(|| ssid.to_string()),
                    profile,
                    gateway_only: false,
                }))
            }
            None => {
                // Some drivers hide the SSID. Accept a gateway-only match, but
                // only when exactly one enabled profile claims that gateway.
                let Some(gateway) = snapshot.gateway else {
                    return Ok(None);
                };

                let mut matches = self.profiles.iter().filter(|profile| {
                    profile.enabled && profile_portal_host(profile) == Some(gateway)
                });
                let first = matches.next().cloned();

                if matches.next().is_some() {
                    return Err(SetupReason::AmbiguousProfile);
                }

                let Some(profile) = first else {
                    return Ok(None);
                };

                self.ensure_provider_available(&profile)?;

                Ok(Some(ProfileMatch {
                    profile,
                    gateway_only: true,
                    adopt_ssid: None,
                }))
            }
        }
    }

    fn ensure_provider_available(&self, profile: &Profile) -> Result<(), SetupReason> {
        if self.providers.contains(&profile.provider) {
            Ok(())
        } else {
            Err(SetupReason::MissingProvider)
        }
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

    fn begin_login(&mut self, profile: &Profile, retry: bool) -> Vec<Effect> {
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
                retry,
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

struct ProfileMatch {
    profile: Profile,
    gateway_only: bool,
    adopt_ssid: Option<String>,
}

fn profile_portal_host(profile: &Profile) -> Option<Ipv4Addr> {
    profile
        .provider_config
        .get_str(PORTAL_HOST_KEY)
        .and_then(|host| host.parse().ok())
}

fn portal_follows_gateway(profile: &Profile) -> bool {
    profile
        .provider_config
        .get_bool("useGateway")
        .unwrap_or(false)
}

fn recheck_ms(profile: &Profile) -> u64 {
    profile
        .recheck_seconds
        .clamp(MIN_RECHECK_SECONDS, MAX_RECHECK_SECONDS)
        * 1000
}

/// Map a provider-detection result to a setup reason. `One` needs no setup;
/// `Multiple` is never auto-picked.
pub fn setup_reason_for_selection(selection: &ProviderSelection) -> Option<SetupReason> {
    match selection {
        ProviderSelection::One(_) => None,
        ProviderSelection::Multiple(_) => Some(SetupReason::MultipleProviders),
        ProviderSelection::None => Some(SetupReason::ProviderUnsure),
    }
}

/// Bounded exponential backoff. Jitter is applied by the supervisor.
/// Login failures get a short, bounded retry window before the normal
/// connectivity backoff. Three rapid attempts cover portal readiness races
/// without letting a broken portal see a tight loop.
pub fn login_retry_ms(attempt: u32) -> u64 {
    match attempt {
        1 => 5_000,
        2 => 10_000,
        3 => 20_000,
        _ => backoff_ms(attempt.saturating_sub(3)),
    }
}

pub fn backoff_ms(attempt: u32) -> u64 {
    // Start at one minute: a campus portal should never see a 10-second retry
    // loop from a large number of clients. The supervisor adds 0–20% jitter.
    const BASE: [u64; 5] = [60_000, 120_000, 300_000, 600_000, 900_000];
    BASE[(attempt.saturating_sub(1) as usize).min(BASE.len() - 1)]
}

/// Supervisor-level gate that guarantees at most one credential-bearing login
/// is in flight, even if several "Log in now" actions arrive concurrently.
#[derive(Debug, Default)]
pub struct LoginGate {
    in_flight: AtomicBool,
}

impl LoginGate {
    pub fn try_begin(&self) -> bool {
        self.in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    pub fn finish(&self) {
        self.in_flight.store(false, Ordering::Release);
    }

    pub fn is_in_flight(&self) -> bool {
        self.in_flight.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use konneva_provider_api::{LoginResult, TransientReason};
    use konneva_types::{CredRef, KeyringStatus, ProbeClass, ProviderConfig, ProviderId};
    use proptest::prelude::*;

    fn profile() -> Profile {
        let mut provider_config = serde_json::Map::new();
        provider_config.insert("portalHost".to_string(), serde_json::json!("192.0.2.1"));
        Profile {
            id: "college".to_string(),
            name: "College Wi-Fi".to_string(),
            ssid: "COLLEGE_SSID".to_string(),
            provider: ProviderId::new("sophos").expect("valid provider id"),
            provider_config: ProviderConfig(provider_config),
            credential_ref: CredRef::new("college").expect("valid credential ref"),
            recheck_seconds: 60,
            enabled: true,
        }
    }

    fn second_profile() -> Profile {
        let mut provider_config = serde_json::Map::new();
        provider_config.insert("portalHost".to_string(), serde_json::json!("192.0.2.2"));
        Profile {
            id: "lab".to_string(),
            name: "Lab Wi-Fi".to_string(),
            ssid: "LAB_SSID".to_string(),
            provider: ProviderId::new("sophos").expect("valid provider id"),
            provider_config: ProviderConfig(provider_config),
            credential_ref: CredRef::new("lab").expect("valid credential ref"),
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
            vpn_active: false,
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
    fn suppressed_login_pauses_until_user_action() {
        let mut machine = machine();
        reach_portal(&mut machine);

        let effects = machine.reduce(Event::LoginSuppressed(SafeMsg::new(
            "Automatic login paused to protect the portal",
        )));

        assert!(matches!(
            machine.state(),
            AppState::AuthFailed {
                failure: AuthFailure::RateLimited(_),
                ..
            }
        ));
        assert!(!machine.auto_login_allowed());
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::Notify(_)))
        );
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
            Effect::ScheduleRetry { delay_ms } if *delay_ms == 5_000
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
        assert_eq!(backoff_ms(0), 60_000);
        assert_eq!(backoff_ms(1), 60_000);
        assert_eq!(backoff_ms(2), 120_000);
        assert_eq!(backoff_ms(3), 300_000);
        assert_eq!(backoff_ms(4), 600_000);
        assert_eq!(backoff_ms(5), 900_000);
        assert_eq!(backoff_ms(99), 900_000);
    }

    #[test]
    fn preflight_failure_stops_before_credentials() {
        let mut machine = machine();
        start_and_connect(&mut machine);

        let effects = machine.reduce(Event::PreflightFailed(SafeMsg::new(
            "TCP connect was refused",
        )));

        assert!(matches!(
            machine.state(),
            AppState::NeedsSetup {
                reason: SetupReason::NetworkUnavailable
            }
        ));
        assert!(!has_probe(&effects));
        assert_eq!(count_login(&effects), 0);
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::Notify(_)))
        );
    }

    #[test]
    fn vpn_active_requires_setup_and_sends_nothing() {
        let mut machine = machine();
        machine.reduce(Event::UserStart);

        let mut snapshot = snapshot("COLLEGE_SSID");
        snapshot.vpn_active = true;
        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot)));

        assert!(matches!(
            machine.state(),
            AppState::NeedsSetup {
                reason: SetupReason::VpnActive
            }
        ));
        assert!(!has_probe(&effects));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn gateway_mismatch_requires_setup_and_sends_nothing() {
        let mut machine = machine();
        machine.reduce(Event::UserStart);

        let mut snapshot = snapshot("COLLEGE_SSID");
        snapshot.gateway = Some("203.0.113.1".parse().expect("valid gateway"));
        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot)));

        assert!(matches!(
            machine.state(),
            AppState::NeedsSetup {
                reason: SetupReason::GatewayMismatch
            }
        ));
        assert!(!has_probe(&effects));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn current_gateway_mode_accepts_a_new_dhcp_gateway() {
        let mut profile = profile();
        profile
            .provider_config
            .0
            .insert("useGateway".to_string(), serde_json::json!(true));
        let mut machine = StateMachine::new(vec![profile]);
        machine.reduce(Event::UserStart);

        let mut snapshot = snapshot("COLLEGE_SSID");
        snapshot.gateway = Some("203.0.113.1".parse().expect("valid gateway"));
        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot)));

        assert!(matches!(machine.state(), AppState::Probing { .. }));
        assert!(has_probe(&effects));
    }

    #[test]
    fn unreadable_ssid_can_match_by_gateway_with_a_warning() {
        let mut machine = machine();
        machine.reduce(Event::UserStart);

        let mut snapshot = snapshot("COLLEGE_SSID");
        snapshot.ssid = None;
        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot)));

        assert!(matches!(machine.state(), AppState::Probing { .. }));
        assert!(has_probe(&effects));
        assert!(effects.iter().any(|effect| matches!(
            effect,
            Effect::Log { message, .. } if message.as_str().contains("gateway only")
        )));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn unreadable_ssid_with_unknown_gateway_is_foreign() {
        let mut machine = machine();
        machine.reduce(Event::UserStart);

        let mut snapshot = snapshot("COLLEGE_SSID");
        snapshot.ssid = None;
        snapshot.gateway = Some("203.0.113.9".parse().expect("valid gateway"));
        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot)));

        assert!(matches!(
            machine.state(),
            AppState::ForeignNetwork { ssid: None }
        ));
        assert!(!has_probe(&effects));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn missing_provider_requires_setup_and_never_falls_through() {
        let mut machine = StateMachine::with_providers(vec![profile()], Vec::new());
        machine.reduce(Event::UserStart);

        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot(
            "COLLEGE_SSID",
        ))));

        assert!(matches!(
            machine.state(),
            AppState::NeedsSetup {
                reason: SetupReason::MissingProvider
            }
        ));
        assert!(!has_probe(&effects));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn two_matching_providers_never_auto_pick() {
        let selection = konneva_provider_api::select_detected_provider([
            (
                ProviderId::new("sophos").expect("valid id"),
                konneva_provider_api::DetectVerdict::Match,
            ),
            (
                ProviderId::new("other").expect("valid id"),
                konneva_provider_api::DetectVerdict::Match,
            ),
        ]);

        assert!(matches!(selection, ProviderSelection::Multiple(_)));
        assert_eq!(
            setup_reason_for_selection(&selection),
            Some(SetupReason::MultipleProviders)
        );
    }

    #[test]
    fn profile_switch_during_login_cancels_and_probes_the_new_profile() {
        let mut machine = StateMachine::new(vec![profile(), second_profile()]);
        machine.reduce(Event::UserStart);
        machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot(
            "COLLEGE_SSID",
        ))));
        machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));
        assert!(machine.login_in_flight());

        let mut lab = snapshot("LAB_SSID");
        lab.gateway = Some("192.0.2.2".parse().expect("valid gateway"));
        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(lab)));

        assert!(matches!(
            machine.state(),
            AppState::Probing { profile_id } if profile_id == "lab"
        ));
        assert!(!machine.login_in_flight());
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::CancelInFlight))
        );
        assert!(has_probe(&effects));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn invalid_credentials_stay_locked_after_reconnect_same_profile() {
        let mut machine = machine();
        reach_portal(&mut machine);
        machine.reduce(Event::LoginFinished(LoginResult::InvalidCredentials));

        machine.reduce(Event::WifiChanged(WifiEvent::Disconnected));
        machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot(
            "COLLEGE_SSID",
        ))));
        let effects = machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));

        assert_eq!(count_login(&effects), 0);
        assert!(matches!(
            machine.state(),
            AppState::PortalDetected { .. } | AppState::AuthFailed { .. }
        ));
    }

    #[test]
    fn invalid_credentials_do_not_block_a_different_profile() {
        let mut machine = StateMachine::new(vec![profile(), second_profile()]);
        machine.reduce(Event::UserStart);
        machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot(
            "COLLEGE_SSID",
        ))));
        machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));
        machine.reduce(Event::LoginFinished(LoginResult::InvalidCredentials));

        let mut lab = snapshot("LAB_SSID");
        lab.gateway = Some("192.0.2.2".parse().expect("gateway"));
        machine.reduce(Event::WifiChanged(WifiEvent::Changed(lab)));
        let effects = machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));

        assert_eq!(count_login(&effects), 1);
    }

    #[test]
    fn session_expiry_reprobes_and_logs_in_again() {
        let mut machine = machine();
        start_and_connect(&mut machine);
        machine.reduce(Event::ProbeFinished(ProbeClass::Internet));
        assert!(matches!(machine.state(), AppState::Connected { .. }));

        let effects = machine.reduce(Event::ProbeTimerFired);
        assert!(matches!(machine.state(), AppState::Probing { .. }));
        assert!(has_probe(&effects));

        let effects = machine.reduce(Event::ProbeFinished(ProbeClass::PortalIntercept));
        assert_eq!(count_login(&effects), 1);

        machine.reduce(Event::LoginFinished(LoginResult::Success));
        assert!(matches!(machine.state(), AppState::Connected { .. }));
    }

    #[test]
    fn internet_return_after_backoff_reconnects() {
        let mut machine = machine();
        start_and_connect(&mut machine);

        machine.reduce(Event::ProbeFinished(ProbeClass::NoInternet));
        assert!(matches!(machine.state(), AppState::Backoff { .. }));

        let effects = machine.reduce(Event::ProbeTimerFired);
        assert!(has_probe(&effects));

        let effects = machine.reduce(Event::ProbeFinished(ProbeClass::Internet));
        assert!(matches!(machine.state(), AppState::Connected { .. }));
        assert_eq!(count_login(&effects), 0);
    }

    #[test]
    fn resume_and_reconnect_restart_with_a_probe() {
        let mut machine = machine();
        start_and_connect(&mut machine);
        machine.reduce(Event::ProbeFinished(ProbeClass::Internet));

        let effects = machine.reduce(Event::Resume);
        assert!(has_probe(&effects));

        machine.reduce(Event::WifiChanged(WifiEvent::Disconnected));
        assert!(matches!(machine.state(), AppState::Disconnected));
        assert!(!machine.login_in_flight());

        let effects = machine.reduce(Event::WifiChanged(WifiEvent::Changed(snapshot(
            "COLLEGE_SSID",
        ))));
        assert!(has_probe(&effects));
        assert!(matches!(machine.state(), AppState::Probing { .. }));
    }

    #[test]
    fn fifty_concurrent_login_now_actions_yield_one_login_permit() {
        use std::sync::Arc;
        use std::sync::atomic::AtomicUsize;

        let gate = Arc::new(LoginGate::default());
        let wins = Arc::new(AtomicUsize::new(0));
        let start = Arc::new(std::sync::Barrier::new(50));
        let attempted = Arc::new(std::sync::Barrier::new(50));
        let mut handles = Vec::new();

        for _ in 0..50 {
            let gate = gate.clone();
            let wins = wins.clone();
            let start = start.clone();
            let attempted = attempted.clone();
            handles.push(std::thread::spawn(move || {
                start.wait();
                let won = gate.try_begin();
                if won {
                    wins.fetch_add(1, Ordering::SeqCst);
                }
                // Hold the permit until every thread has attempted, otherwise
                // the winner finishes and later threads legitimately acquire it.
                attempted.wait();
                if won {
                    gate.finish();
                }
            }));
        }

        for handle in handles {
            handle.join().expect("worker should not panic");
        }

        assert_eq!(wins.load(Ordering::SeqCst), 1);
        assert!(!gate.is_in_flight());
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
            Just(Event::ProbeTimerFired),
            Just(Event::PreflightFailed(SafeMsg::new("preflight failed"))),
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
        fn reducer_upholds_seven_invariants(
            events in proptest::collection::vec(event_strategy(), 1..80)
        ) {
            let mut machine = machine();
            let mut portal_ready = false;

            for event in events {
                let was_monitoring = machine.is_monitoring();
                let was_login_in_flight = machine.login_in_flight();
                let was_auto_login_allowed = machine.auto_login_allowed();
                let before_forbidden = matches!(
                    machine.state(),
                    AppState::Stopped
                        | AppState::Disconnected
                        | AppState::ForeignNetwork { .. }
                        | AppState::NeedsSetup { .. }
                        | AppState::AuthFailed { .. }
                        | AppState::Error { .. }
                );
                let before_stopped = matches!(machine.state(), AppState::Stopped);
                let before_auth_failed = matches!(machine.state(), AppState::AuthFailed { .. });
                let is_start = matches!(event, Event::UserStart);
                let portal_this_event =
                    matches!(event, Event::ProbeFinished(ProbeClass::PortalIntercept));
                let transient_finish = matches!(
                    event,
                    Event::LoginFinished(
                        LoginResult::Transient(_) | LoginResult::Unexpected(_)
                    )
                );

                let effects = machine.reduce(event.clone());

                let logins = effects.iter()
                    .filter(|effect| matches!(effect, Effect::Login { .. }))
                    .count();
                let probes = effects.iter()
                    .filter(|effect| matches!(effect, Effect::Probe { .. }))
                    .count();
                let retries = effects.iter()
                    .filter(|effect| matches!(effect, Effect::ScheduleRetry { .. }))
                    .count();
                let cancels = effects.iter()
                    .filter(|effect| matches!(effect, Effect::CancelInFlight))
                    .count();

                // 1. No login from a forbidden state.
                // 2. At most one login, never while another is in flight.
                prop_assert!(logins <= 1, "at most one login per event");
                if logins > 0 {
                    prop_assert!(!was_login_in_flight, "login while one is in flight");
                    prop_assert!(!before_forbidden, "login from a forbidden state");
                    // 5. Every automatic login follows a portal probe.
                    prop_assert!(
                        portal_ready || portal_this_event,
                        "login without a PortalIntercept probe"
                    );
                    // 3. No automatic login after a permanent failure until
                    //    credentials change, the user acts, or the network
                    //    profile changes.
                    prop_assert!(
                        was_auto_login_allowed,
                        "automatic login while auto-login was paused"
                    );
                }

                // 4. Stopped emits no probe or login.
                if before_stopped && !is_start {
                    prop_assert_eq!(probes, 0);
                    prop_assert_eq!(logins, 0);
                }

                // 7. Retries only follow transient failures.
                if retries > 0 {
                    prop_assert!(transient_finish, "retry scheduled for a non-transient result");
                }
                if before_auth_failed && matches!(event, Event::RetryTimerFired) {
                    prop_assert_eq!(retries, 0);
                    prop_assert_eq!(probes, 0);
                }

                // 6. A profile/network change cancels in-flight work.
                if was_monitoring
                    && matches!(
                        event,
                        Event::WifiChanged(_) | Event::ProfilesChanged(_) | Event::Resume
                    )
                {
                    prop_assert!(cancels > 0, "network/profile change did not cancel");
                    prop_assert!(!machine.login_in_flight());
                }

                portal_ready = portal_this_event;
            }
        }
    }
}
