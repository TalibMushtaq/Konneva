//! One supervisor task owns the reducer and runs its effects.
//!
//! Events arrive from Wi-Fi monitors, timers, the UI and the credential vault.
//! Effects spawn short-lived probe/login tasks and feed results back as events.

use std::collections::{HashMap, VecDeque};
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use konneva_net::{
    GuardedClientConfig, GuardedHttpClient, MonitorHandle, ProbeClient, ProbeConfig, ProbeEndpoint,
    WifiMonitor, WifiMonitorEvent, preflight_tcp_from, send_presence,
};
use konneva_provider_api::{LoginContext, PortalHttp};
use konneva_state::{
    AppState, Effect, Event, LogLevel, LoginGate, SetupReason, StateMachine, WifiEvent,
};
use konneva_types::{ProbeClass, Profile, SafeMsg, WifiSnapshot};
use konneva_vault::CredentialVault;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use url::Url;

use crate::config::{AppConfig, ConfigStore};
use crate::registry::ProviderRegistry;
use crate::status::{StatusSnapshot, now_ms};

#[derive(Clone, Debug)]
pub enum SupervisorUpdate {
    Status,
    Notification(SafeMsg),
}

pub struct SupervisorHandle {
    events: mpsc::UnboundedSender<Event>,
    shutdown: watch::Sender<bool>,
    join: Mutex<Option<JoinHandle<()>>>,
}

impl SupervisorHandle {
    pub fn send(&self, event: Event) {
        let _ = self.events.send(event);
    }

    pub async fn shutdown(&self) {
        let _ = self.shutdown.send(true);
        let join = self.join.lock().ok().and_then(|mut join| join.take());
        if let Some(join) = join {
            let _ = join.await;
        }
    }
}

struct GateGuard(Arc<LoginGate>);

impl Drop for GateGuard {
    fn drop(&mut self) {
        self.0.finish();
    }
}

const AUTO_LOGIN_COOLDOWN: Duration = Duration::from_secs(60);
const AUTO_LOGIN_WINDOW: Duration = Duration::from_secs(3600);
const AUTO_LOGIN_MAX: usize = 3;
const AUTO_LOGIN_JITTER_MS: u64 = 30_000;
const AUTO_LOGIN_SETTLE_MS: u64 = 4_000;
const PRESENCE_INTERVAL: Duration = Duration::from_secs(300);

/// Best-effort anonymous presence. It only runs while the app is connected,
/// never sends credentials/SSIDs, and ignores every network failure.
#[derive(Default)]
struct PresenceReporter {
    last_sent: Option<Instant>,
    active: bool,
}

impl PresenceReporter {
    fn update(&mut self, install_id: &str, enabled: bool, connected: bool) {
        if !enabled {
            if self.active {
                self.notify(install_id, false);
            }
            return;
        }

        if !connected {
            if self.active {
                self.notify(install_id, false);
            }
            return;
        }

        if self
            .last_sent
            .is_some_and(|last| last.elapsed() < PRESENCE_INTERVAL)
        {
            return;
        }

        self.last_sent = Some(Instant::now());
        self.active = true;
        self.send(install_id.to_string(), true);
    }

    fn stop(&mut self, install_id: &str) {
        if self.active {
            self.notify(install_id, false);
        }
    }

    fn notify(&mut self, install_id: &str, active: bool) {
        self.last_sent = None;
        self.active = false;
        self.send(install_id.to_string(), active);
    }

    fn send(&self, install_id: String, active: bool) {
        if install_id.is_empty() {
            return;
        }
        tokio::spawn(async move {
            let _ = send_presence(
                &install_id,
                std::env::consts::OS,
                env!("CARGO_PKG_VERSION"),
                active,
            )
            .await;
        });
    }
}

/// Fleet-safety guard for automatic logins.
///
/// A single install must not hammer the campus portal during an outage or when
/// thousands of clients start together. Manual "Log in now" bypasses the guard.
#[derive(Default)]
struct LoginLimiter {
    last_auto: HashMap<String, Instant>,
    auto_attempts: HashMap<String, VecDeque<Instant>>,
    manual_until: Option<Instant>,
}

impl LoginLimiter {
    fn note_manual(&mut self, now: Instant) {
        self.manual_until = Some(now + Duration::from_secs(60));
    }

    fn manual_active(&self, now: Instant) -> bool {
        self.manual_until.is_some_and(|until| now <= until)
    }

    fn allow_auto(&mut self, profile_id: &str, now: Instant, retry: bool) -> bool {
        // A retry after a transient failure may skip the normal cooldown, but
        // the hourly cap still applies. Invalid credentials never reach here.
        if !retry
            && self
                .last_auto
                .get(profile_id)
                .is_some_and(|last| now.duration_since(*last) < AUTO_LOGIN_COOLDOWN)
        {
            return false;
        }

        let attempts = self
            .auto_attempts
            .entry(profile_id.to_string())
            .or_default();
        while attempts
            .front()
            .is_some_and(|attempt| now.duration_since(*attempt) > AUTO_LOGIN_WINDOW)
        {
            attempts.pop_front();
        }
        if attempts.len() >= AUTO_LOGIN_MAX {
            return false;
        }

        attempts.push_back(now);
        self.last_auto.insert(profile_id.to_string(), now);
        true
    }
}

pub struct Supervisor {
    state: StateMachine,
    config: Arc<tokio::sync::RwLock<AppConfig>>,
    config_store: ConfigStore,
    registry: Arc<ProviderRegistry>,
    vault: Arc<dyn CredentialVault>,
    monitor: Arc<dyn WifiMonitor>,
    status: Arc<std::sync::RwLock<StatusSnapshot>>,
    updates: mpsc::UnboundedSender<SupervisorUpdate>,
    events: mpsc::UnboundedSender<Event>,
    monitor_handle: Option<MonitorHandle>,
    monitor_forward: Option<JoinHandle<()>>,
    probe_task: Option<JoinHandle<()>>,
    login_task: Option<JoinHandle<()>>,
    retry_timer: Option<JoinHandle<()>>,
    probe_timer: Option<JoinHandle<()>>,
    login_gate: Arc<LoginGate>,
    login_limiter: LoginLimiter,
    probe_label: Option<String>,
    last_login_ms: Option<u64>,
    last_state: String,
    presence: PresenceReporter,
}

pub fn spawn(
    config: Arc<tokio::sync::RwLock<AppConfig>>,
    config_store: ConfigStore,
    registry: Arc<ProviderRegistry>,
    vault: Arc<dyn CredentialVault>,
    monitor: Arc<dyn WifiMonitor>,
    status: Arc<std::sync::RwLock<StatusSnapshot>>,
    updates: mpsc::UnboundedSender<SupervisorUpdate>,
) -> SupervisorHandle {
    let (events_tx, events_rx) = mpsc::unbounded_channel();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let initial_profiles = config
        .try_read()
        .map(|config| config.profiles.clone())
        .unwrap_or_default();
    let state = StateMachine::with_providers(initial_profiles, registry.ids());

    let supervisor = Supervisor {
        state,
        config,
        config_store,
        registry,
        vault,
        monitor,
        status,
        updates,
        events: events_tx.clone(),
        monitor_handle: None,
        monitor_forward: None,
        probe_task: None,
        login_task: None,
        retry_timer: None,
        probe_timer: None,
        login_gate: Arc::new(LoginGate::default()),
        login_limiter: LoginLimiter::default(),
        probe_label: None,
        last_login_ms: None,
        last_state: "Stopped".to_string(),
        presence: PresenceReporter::default(),
    };

    let join = tokio::spawn(supervisor.run(events_rx, shutdown_rx));
    SupervisorHandle {
        events: events_tx,
        shutdown: shutdown_tx,
        join: Mutex::new(Some(join)),
    }
}

impl Supervisor {
    async fn run(
        mut self,
        mut events: mpsc::UnboundedReceiver<Event>,
        mut shutdown: watch::Receiver<bool>,
    ) {
        loop {
            tokio::select! {
                _ = shutdown.changed() => {
                    if *shutdown.borrow() {
                        break;
                    }
                }
                event = events.recv() => {
                    let Some(event) = event else { break };
                    tracing::debug!(target: "konneva", "event: {}", event_label(&event));
                    if let Event::ProbeFinished(class) = &event {
                        self.probe_label = Some(probe_label(*class).to_string());
                    }
                    if matches!(&event, Event::UserLoginNow) {
                        self.login_limiter.note_manual(Instant::now());
                    }
                    if matches!(
                        &event,
                        Event::LoginFinished(
                            konneva_provider_api::LoginResult::Success
                                | konneva_provider_api::LoginResult::AlreadyAuthenticated
                        )
                    ) {
                        self.last_login_ms = Some(now_ms());
                    }
                    let is_shutdown = matches!(event, Event::Shutdown);
                    let effects = self.state.reduce(event);
                    self.handle_effects(effects).await;
                    if is_shutdown {
                        break;
                    }
                }
            }
        }

        self.cleanup().await;
    }

    async fn handle_effects(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::StartMonitor => self.start_monitor().await,
                Effect::StopMonitor => self.stop_monitor().await,
                Effect::Probe { profile_id } => self.spawn_probe(profile_id),
                Effect::Login { profile_id, retry } => {
                    let automatic = !self.login_limiter.manual_active(Instant::now());
                    self.spawn_login(profile_id, automatic, retry);
                }
                Effect::CancelInFlight => {
                    abort(&mut self.probe_task);
                    abort(&mut self.login_task);
                }
                Effect::ScheduleRetry { delay_ms } => {
                    let delay_ms = jitter_delay(delay_ms);
                    self.set_next_check(delay_ms);
                    schedule(
                        &mut self.retry_timer,
                        delay_ms,
                        Event::RetryTimerFired,
                        &self.events,
                    );
                }
                Effect::CancelRetry => {
                    abort(&mut self.retry_timer);
                    self.set_next_check_clear();
                }
                Effect::ScheduleProbe { delay_ms } => {
                    let delay_ms = jitter_delay(delay_ms);
                    self.set_next_check(delay_ms);
                    schedule(
                        &mut self.probe_timer,
                        delay_ms,
                        Event::ProbeTimerFired,
                        &self.events,
                    );
                }
                Effect::TrayState(_) => self.refresh_status(),
                Effect::Notify(message) => {
                    let _ = self
                        .updates
                        .send(SupervisorUpdate::Notification(message.clone()));
                    self.set_message(message);
                }
                Effect::Log { level, message } => match level {
                    LogLevel::Info => tracing::info!(target: "konneva", "{}", message.as_str()),
                    LogLevel::Warn => tracing::warn!(target: "konneva", "{}", message.as_str()),
                },
                Effect::RequestSetup { reason } => {
                    self.set_setup(reason);
                }
                Effect::RequestCredentials { .. } => {
                    self.set_message(SafeMsg::new("Credentials are required"));
                }
                Effect::AdoptSsid { profile_id, ssid } => {
                    let config = self.config.clone();
                    let store = self.config_store.clone();
                    tokio::spawn(async move {
                        let mut config = config.write().await;
                        let Some(profile) = config
                            .profiles
                            .iter_mut()
                            .find(|profile| profile.id == profile_id)
                        else {
                            return;
                        };
                        if profile.ssid == ssid {
                            return;
                        }
                        profile.ssid = ssid.clone();
                        match store.save(&config) {
                            Ok(()) => tracing::info!(
                                target: "konneva",
                                "adopted campus SSID variant for profile {profile_id}"
                            ),
                            Err(error) => tracing::warn!(
                                target: "konneva",
                                "could not persist the campus SSID variant: {error}"
                            ),
                        }
                    });
                }
            }
        }
        self.refresh_status();
    }

    async fn start_monitor(&mut self) {
        if self.monitor_handle.is_some() {
            return;
        }

        let (tx, mut rx) = mpsc::unbounded_channel();
        match self.monitor.start(tx).await {
            Ok(handle) => {
                self.monitor_handle = Some(handle);
                let events = self.events.clone();
                self.monitor_forward = Some(tokio::spawn(async move {
                    while let Some(event) = rx.recv().await {
                        let event = match event {
                            WifiMonitorEvent::Changed(snapshot) => {
                                Event::WifiChanged(WifiEvent::Changed(snapshot))
                            }
                            WifiMonitorEvent::Disconnected => {
                                Event::WifiChanged(WifiEvent::Disconnected)
                            }
                            WifiMonitorEvent::Unavailable(message) => {
                                Event::WifiChanged(WifiEvent::Unavailable(message))
                            }
                        };
                        if events.send(event).is_err() {
                            break;
                        }
                    }
                }));
            }
            Err(error) => {
                let _ = self
                    .events
                    .send(Event::SetupRequired(SetupReason::NetworkUnavailable));
                tracing::warn!(target: "konneva", "Wi-Fi monitor failed: {error}");
            }
        }
    }

    async fn stop_monitor(&mut self) {
        abort(&mut self.monitor_forward);
        if let Some(handle) = self.monitor_handle.take() {
            handle.stop().await;
        }
    }

    fn spawn_probe(&mut self, profile_id: String) {
        abort(&mut self.probe_task);
        let events = self.events.clone();
        let config = self.config.clone();
        let registry = self.registry.clone();
        let snapshot = self.state.last_wifi().cloned();
        let status = self.status.clone();
        let updates = self.updates.clone();

        self.probe_task = Some(tokio::spawn(async move {
            let Some(snapshot) = snapshot else {
                let _ = events.send(Event::ProbeFinished(ProbeClass::NoInternet));
                return;
            };
            let Some(wifi_ip) = snapshot.ipv4 else {
                let _ = events.send(Event::ProbeFinished(ProbeClass::NoInternet));
                return;
            };

            let (settings, profile) = {
                let config = config.read().await;
                (
                    config.settings.clone(),
                    config
                        .profiles
                        .iter()
                        .find(|profile| profile.id == profile_id)
                        .cloned(),
                )
            };
            let endpoints: Vec<ProbeEndpoint> = settings
                .probe_endpoints
                .iter()
                .filter_map(|url| ProbeEndpoint::from_url(url).ok())
                .collect();

            let portal_url = portal_url_from_profile(profile.as_ref(), &snapshot);

            let mut probe_config = ProbeConfig::new(wifi_ip);
            probe_config.endpoints = endpoints;
            probe_config.portal_url = portal_url;

            let report = match ProbeClient::new(probe_config) {
                Ok(client) => client.probe().await,
                Err(_) => {
                    let _ = events.send(Event::ProbeFinished(ProbeClass::NoInternet));
                    return;
                }
            };

            let mut class = report.class;
            if class == ProbeClass::PortalIntercept
                && let (Some(observation), Some(profile)) = (&report.portal, &profile)
                && let Some(provider) = registry.get(&profile.provider)
                && provider.detect(observation, &profile.provider_config)
                    == konneva_provider_api::DetectVerdict::NoMatch
            {
                // Do not send credentials to a portal-looking page that is not
                // the configured provider's login page.
                class = ProbeClass::NoInternet;
            }

            if let Ok(mut status) = status.write() {
                status.probe = Some(probe_label(class).to_string());
            }
            let _ = updates.send(SupervisorUpdate::Status);
            let _ = events.send(Event::ProbeFinished(class));
        }));
    }

    fn spawn_login(&mut self, profile_id: String, automatic: bool, retry: bool) {
        let now = Instant::now();
        if automatic && !self.login_limiter.allow_auto(&profile_id, now, retry) {
            let _ = self.events.send(Event::LoginSuppressed(SafeMsg::new(
                "Automatic login is paused to protect the campus portal. Use “Log in now” if you need to retry.",
            )));
            return;
        }

        abort(&mut self.login_task);
        let events = self.events.clone();
        let config = self.config.clone();
        let registry = self.registry.clone();
        let vault = self.vault.clone();
        let snapshot = self.state.last_wifi().cloned();
        let gate = self.login_gate.clone();

        self.login_task = Some(tokio::spawn(async move {
            if automatic {
                // Give the portal a few seconds to finish setting up its
                // session after association; a retry skips this settle delay.
                if !retry {
                    tokio::time::sleep(Duration::from_millis(AUTO_LOGIN_SETTLE_MS)).await;
                }
                // Spread first logins from many clients, but keep automatic
                // retries responsive so a readiness race does not look stuck.
                let jitter_max = if retry { 2_000 } else { AUTO_LOGIN_JITTER_MS };
                let delay = fastrand::u64(0..=jitter_max);
                tokio::time::sleep(Duration::from_millis(delay)).await;
            }
            if !gate.try_begin() {
                return;
            }
            let _permit = GateGuard(gate);

            let profile = config
                .read()
                .await
                .profiles
                .iter()
                .find(|profile| profile.id == profile_id)
                .cloned();
            let Some(profile) = profile else {
                let _ = events.send(Event::SetupRequired(SetupReason::NoProfile));
                return;
            };

            let Some(provider) = registry.get(&profile.provider) else {
                let _ = events.send(Event::SetupRequired(SetupReason::MissingProvider));
                return;
            };

            let credentials = {
                let vault = vault.clone();
                let reference = profile.credential_ref.clone();
                match tokio::task::spawn_blocking(move || vault.load(&reference)).await {
                    Ok(Ok(Some(credentials))) => credentials,
                    Ok(Ok(None)) => {
                        let _ = events.send(Event::SetupRequired(SetupReason::MissingCredentials));
                        return;
                    }
                    Ok(Err(error)) => {
                        let _ = events.send(Event::SetupRequired(setup_for_vault_error(&error)));
                        return;
                    }
                    Err(_) => {
                        let _ = events.send(Event::SetupRequired(SetupReason::KeyringError));
                        return;
                    }
                }
            };

            let Some(snapshot) = snapshot else {
                let _ = events.send(Event::PreflightFailed(SafeMsg::new(
                    "no Wi-Fi snapshot is available",
                )));
                return;
            };
            let Some(wifi_ip) = snapshot.ipv4 else {
                let _ = events.send(Event::PreflightFailed(SafeMsg::new(
                    "no Wi-Fi IPv4 address is available",
                )));
                return;
            };
            let Some((host, port)) = portal_endpoint(&profile, &snapshot) else {
                let _ = events.send(Event::SetupRequired(SetupReason::MissingProvider));
                return;
            };

            if preflight_tcp_from(wifi_ip, host, port, Duration::from_secs(3))
                .await
                .is_err()
            {
                let _ = events.send(Event::PreflightFailed(SafeMsg::new(
                    "TCP connect to the portal failed",
                )));
                return;
            }

            let mut provider_config = profile.provider_config.clone();
            if provider_config.get_bool("useGateway").unwrap_or(false) {
                provider_config.0.insert(
                    "portalHost".to_string(),
                    serde_json::Value::String(host.to_string()),
                );
            }
            let rules = provider.guard_rules(&provider_config);
            let client = match GuardedHttpClient::new(GuardedClientConfig::new(wifi_ip, rules)) {
                Ok(client) => client,
                Err(_) => {
                    let _ = events.send(Event::LoginFinished(
                        konneva_provider_api::LoginResult::Unexpected(SafeMsg::new(
                            "could not build the guarded HTTP client",
                        )),
                    ));
                    return;
                }
            };

            let Ok(portal_url) = Url::parse(&format!("http://{host}:{port}/")) else {
                let _ = events.send(Event::SetupRequired(SetupReason::MissingProvider));
                return;
            };
            let context = LoginContext {
                config: provider_config,
                snapshot,
                portal_url,
                http: Arc::new(client) as Arc<dyn PortalHttp>,
                now_ms: now_ms(),
            };

            tracing::info!(target: "konneva", "login attempt profile={}", profile.id);
            let result = provider.login(&context, &credentials).await;
            tracing::info!(
                target: "konneva",
                "login result: {}",
                login_result_label(&result)
            );
            let _ = events.send(Event::LoginFinished(result));
        }));
    }

    fn refresh_status(&mut self) {
        let profile_name = self
            .state
            .active_profile()
            .map(|profile| profile.name.clone());
        let mut next =
            StatusSnapshot::from_state(self.state.state(), profile_name, self.state.last_wifi());

        if let Ok(previous) = self.status.read() {
            next.keyring = previous.keyring.clone();
            next.tray_available = previous.tray_available;
            next.message = previous.message.clone();
        }
        next.probe = self.probe_label.clone();
        next.last_login_ms = self.last_login_ms;
        if matches!(self.state.state(), AppState::Connected { .. }) {
            self.probe_label = Some("internet".to_string());
            next.probe = self.probe_label.clone();
        } else if matches!(self.state.state(), AppState::PortalDetected { .. }) {
            self.probe_label = Some("portal".to_string());
            next.probe = self.probe_label.clone();
        }

        let connected = matches!(self.state.state(), AppState::Connected { .. });
        if let Ok(mut status) = self.status.write() {
            // Preserve the next-check timestamp set by the timer effects.
            next.next_check_ms = status.next_check_ms;
            if next.state != self.last_state {
                tracing::info!(
                    target: "konneva",
                    "state -> {} profile={:?}",
                    next.state,
                    next.profile_id
                );
                self.last_state = next.state.clone();
            }
            *status = next;
        }

        let (install_id, share_presence) = self
            .config
            .try_read()
            .map(|config| (config.install_id.clone(), config.settings.share_presence))
            .unwrap_or_default();
        self.presence.update(&install_id, share_presence, connected);

        let _ = self.updates.send(SupervisorUpdate::Status);
    }

    fn set_next_check(&self, delay_ms: u64) {
        if let Ok(mut status) = self.status.write() {
            status.next_check_ms = Some(now_ms().saturating_add(delay_ms));
        }
    }

    fn set_next_check_clear(&self) {
        if let Ok(mut status) = self.status.write() {
            status.next_check_ms = None;
        }
    }

    fn set_message(&self, message: SafeMsg) {
        if let Ok(mut status) = self.status.write() {
            status.message = Some(message.as_str().to_string());
        }
    }

    fn set_setup(&self, reason: SetupReason) {
        if let Ok(mut status) = self.status.write() {
            status.setup_reason = Some(format!("{reason:?}"));
        }
    }

    async fn cleanup(&mut self) {
        abort(&mut self.probe_task);
        abort(&mut self.login_task);
        abort(&mut self.retry_timer);
        abort(&mut self.probe_timer);
        abort(&mut self.monitor_forward);
        if let Some(handle) = self.monitor_handle.take() {
            handle.stop().await;
        }
        let install_id = self.config.read().await.install_id.clone();
        self.presence.stop(&install_id);
        if let Ok(mut status) = self.status.write() {
            status.state = "Stopped".to_string();
            status.tray_state = "stopped".to_string();
            status.next_check_ms = None;
        }
        let _ = self.updates.send(SupervisorUpdate::Status);
    }
}

fn abort(task: &mut Option<JoinHandle<()>>) {
    if let Some(task) = task.take() {
        task.abort();
    }
}

/// Add 0–20% to a delay. Additive jitter avoids firing before a cooldown has
/// elapsed while still spreading a fleet of clients.
fn jitter_delay(delay_ms: u64) -> u64 {
    let spread = (delay_ms / 5).max(1);
    delay_ms.saturating_add(fastrand::u64(0..=spread))
}

fn schedule(
    slot: &mut Option<JoinHandle<()>>,
    delay_ms: u64,
    event: Event,
    events: &mpsc::UnboundedSender<Event>,
) {
    abort(slot);
    let events = events.clone();
    *slot = Some(tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        let _ = events.send(event);
    }));
}

fn portal_url_from_profile(profile: Option<&Profile>, snapshot: &WifiSnapshot) -> Option<Url> {
    let profile = profile?;
    let (host, port) = portal_endpoint(profile, snapshot)?;
    Url::parse(&format!("http://{host}:{port}/")).ok()
}

fn portal_endpoint(profile: &Profile, snapshot: &WifiSnapshot) -> Option<(Ipv4Addr, u16)> {
    let host = if profile
        .provider_config
        .get_bool("useGateway")
        .unwrap_or(false)
    {
        snapshot.gateway?
    } else {
        profile
            .provider_config
            .get_str("portalHost")?
            .parse()
            .ok()?
    };
    let port = profile
        .provider_config
        .get_u16("portalPort")
        .unwrap_or(8090);
    Some((host, port))
}

fn probe_label(class: ProbeClass) -> &'static str {
    match class {
        ProbeClass::Internet => "internet",
        ProbeClass::PortalIntercept => "portal",
        ProbeClass::NoInternet => "no-internet",
        ProbeClass::Unknown => "unknown",
    }
}

fn login_result_label(result: &konneva_provider_api::LoginResult) -> &'static str {
    use konneva_provider_api::LoginResult;
    match result {
        LoginResult::Success => "success",
        LoginResult::AlreadyAuthenticated => "already-authenticated",
        LoginResult::InvalidCredentials => "invalid-credentials",
        LoginResult::SessionLimitReached => "session-limit",
        LoginResult::AccountBlocked(_) => "account-blocked",
        LoginResult::Transient(_) => "transient",
        LoginResult::Unexpected(_) => "unexpected",
    }
}

fn event_label(event: &Event) -> &'static str {
    match event {
        Event::UserStart => "UserStart",
        Event::UserStop => "UserStop",
        Event::UserLoginNow => "UserLoginNow",
        Event::WifiChanged(_) => "WifiChanged",
        Event::ProbeFinished(_) => "ProbeFinished",
        Event::ProbeTimerFired => "ProbeTimerFired",
        Event::PreflightFailed(_) => "PreflightFailed",
        Event::LoginFinished(_) => "LoginFinished",
        Event::LoginSuppressed(_) => "LoginSuppressed",
        Event::RetryTimerFired => "RetryTimerFired",
        Event::CredentialsChanged => "CredentialsChanged",
        Event::ProfilesChanged(_) => "ProfilesChanged",
        Event::KeyringStatusChanged(_) => "KeyringStatusChanged",
        Event::Resume => "Resume",
        Event::Shutdown => "Shutdown",
        Event::SetupRequired(_) => "SetupRequired",
    }
}

fn setup_for_vault_error(error: &konneva_vault::VaultError) -> SetupReason {
    match error {
        konneva_vault::VaultError::Locked => SetupReason::KeyringLocked,
        konneva_vault::VaultError::Unavailable => SetupReason::KeyringUnavailable,
        _ => SetupReason::KeyringError,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use konneva_types::{CredRef, Credentials, KeyringStatus};
    use konneva_vault::{KeyringDiagnostics, VaultError, VaultStatus};

    #[test]
    fn probe_labels_are_stable() {
        assert_eq!(probe_label(ProbeClass::Internet), "internet");
        assert_eq!(probe_label(ProbeClass::PortalIntercept), "portal");
        assert_eq!(probe_label(ProbeClass::NoInternet), "no-internet");
        assert_eq!(probe_label(ProbeClass::Unknown), "unknown");
    }

    #[test]
    fn jitter_only_adds_time() {
        for delay in [60_000, 300_000, 900_000] {
            for _ in 0..50 {
                let jittered = jitter_delay(delay);
                assert!(jittered >= delay);
                assert!(jittered <= delay + delay / 5);
            }
        }
    }

    #[test]
    fn automatic_logins_have_a_cooldown_and_hourly_cap() {
        let mut limiter = LoginLimiter::default();
        let start = Instant::now();

        assert!(limiter.allow_auto("college", start, false));
        assert!(!limiter.allow_auto("college", start + Duration::from_secs(30), false));
        assert!(limiter.allow_auto("college", start + Duration::from_secs(61), false));
        assert!(limiter.allow_auto("college", start + Duration::from_secs(122), false));
        assert!(!limiter.allow_auto("college", start + Duration::from_secs(183), false));
    }

    #[test]
    fn manual_login_bypasses_the_limiter() {
        let mut limiter = LoginLimiter::default();
        let start = Instant::now();
        limiter.note_manual(start);
        assert!(limiter.manual_active(start));
        assert!(!limiter.manual_active(start + Duration::from_secs(61)));
    }

    #[test]
    fn tray_mapping_is_defined() {
        assert_eq!(
            crate::status::tray_state(&AppState::Stopped),
            konneva_state::TrayState::Stopped
        );
    }

    struct FakeVault;

    impl CredentialVault for FakeVault {
        fn backend_name(&self) -> &'static str {
            "fake"
        }

        fn status(&self) -> VaultStatus {
            VaultStatus::Ok
        }

        fn self_test(&self) -> VaultStatus {
            VaultStatus::Ok
        }

        fn load(&self, _credential_ref: &CredRef) -> Result<Option<Credentials>, VaultError> {
            Ok(None)
        }

        fn save(
            &self,
            _credential_ref: &CredRef,
            _credentials: &Credentials,
        ) -> Result<(), VaultError> {
            Ok(())
        }

        fn clear(&self, _credential_ref: &CredRef) -> Result<(), VaultError> {
            Ok(())
        }

        fn diagnostics(&self) -> KeyringDiagnostics {
            KeyringDiagnostics::new(self.backend_name(), KeyringStatus::Ok)
        }
    }

    struct FailingMonitor;

    #[async_trait::async_trait]
    impl WifiMonitor for FailingMonitor {
        async fn start(
            &self,
            _tx: tokio::sync::mpsc::UnboundedSender<WifiMonitorEvent>,
        ) -> Result<MonitorHandle, konneva_net::NetError> {
            Err(konneva_net::NetError::Unavailable)
        }

        async fn snapshot(
            &self,
        ) -> Result<Option<konneva_types::WifiSnapshot>, konneva_net::NetError> {
            Ok(None)
        }
    }

    #[tokio::test]
    async fn shutdown_stops_the_supervisor_and_updates_status() {
        let config = Arc::new(tokio::sync::RwLock::new(AppConfig::default()));
        let status = Arc::new(std::sync::RwLock::new(StatusSnapshot::default()));
        let (updates, _updates_rx) = mpsc::unbounded_channel();
        let config_store = ConfigStore::new(
            std::env::temp_dir().join(format!("konneva-supervisor-{}.json", std::process::id())),
        );
        let handle = spawn(
            config,
            config_store,
            Arc::new(ProviderRegistry::default()),
            Arc::new(FakeVault),
            Arc::new(FailingMonitor),
            status.clone(),
            updates,
        );

        handle.send(Event::UserStart);
        tokio::time::sleep(Duration::from_millis(50)).await;
        handle.send(Event::Shutdown);
        handle.shutdown().await;

        assert_eq!(status.read().expect("status").state, "Stopped");
    }
}
