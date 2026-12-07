//! IPC-facing status DTOs. No passwords or cookies are ever included.

use konneva_state::{AppState, SetupReason, TrayState};
use konneva_types::{KeyringStatus, WifiSnapshot};
use konneva_vault::KeyringDiagnostics;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyringStatusDto {
    pub backend: String,
    pub status: String,
    pub dbus_name: Option<String>,
    pub detail: Option<String>,
}

impl From<&KeyringDiagnostics> for KeyringStatusDto {
    fn from(value: &KeyringDiagnostics) -> Self {
        Self {
            backend: value.backend.to_string(),
            status: keyring_label(&value.status),
            dbus_name: value.dbus_name.map(str::to_string),
            detail: value
                .detail
                .as_ref()
                .map(|detail| detail.as_str().to_string()),
        }
    }
}

impl From<KeyringDiagnostics> for KeyringStatusDto {
    fn from(value: KeyringDiagnostics) -> Self {
        Self::from(&value)
    }
}

impl Default for KeyringStatusDto {
    fn default() -> Self {
        Self {
            backend: "unknown".to_string(),
            status: "unavailable".to_string(),
            dbus_name: None,
            detail: None,
        }
    }
}

fn keyring_label(status: &KeyringStatus) -> String {
    match status {
        KeyringStatus::Ok => "ok",
        KeyringStatus::Locked => "locked",
        KeyringStatus::Unavailable => "unavailable",
        KeyringStatus::Error(_) => "error",
    }
    .to_string()
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusSnapshot {
    pub state: String,
    pub profile_id: Option<String>,
    pub profile_name: Option<String>,
    pub ssid: Option<String>,
    pub ipv4: Option<String>,
    pub gateway: Option<String>,
    pub vpn_active: bool,
    pub probe: Option<String>,
    pub last_login_ms: Option<u64>,
    pub next_check_ms: Option<u64>,
    pub tray_available: bool,
    pub tray_state: String,
    pub keyring: KeyringStatusDto,
    pub setup_reason: Option<String>,
    pub message: Option<String>,
}

impl StatusSnapshot {
    pub fn from_state(
        state: &AppState,
        profile_name: Option<String>,
        wifi: Option<&WifiSnapshot>,
    ) -> Self {
        let (state_name, profile_id, setup_reason) = match state {
            AppState::Stopped => ("Stopped", None, None),
            AppState::Disconnected => ("Disconnected", None, None),
            AppState::ForeignNetwork { .. } => ("ForeignNetwork", None, None),
            AppState::NeedsSetup { reason } => ("NeedsSetup", None, Some(setup_label(reason))),
            AppState::Probing { profile_id } => ("Probing", Some(profile_id.clone()), None),
            AppState::PortalDetected { profile_id } => {
                ("PortalDetected", Some(profile_id.clone()), None)
            }
            AppState::Authenticating { profile_id } => {
                ("Authenticating", Some(profile_id.clone()), None)
            }
            AppState::Connected { profile_id } => ("Connected", Some(profile_id.clone()), None),
            AppState::AuthFailed { profile_id, .. } => {
                ("AuthFailed", Some(profile_id.clone()), None)
            }
            AppState::Backoff { profile_id, .. } => ("Backoff", Some(profile_id.clone()), None),
            AppState::Error { profile_id, .. } => ("Error", profile_id.clone(), None),
        };

        Self {
            state: state_name.to_string(),
            profile_id,
            profile_name,
            ssid: wifi.and_then(|wifi| wifi.ssid.clone()),
            ipv4: wifi.and_then(|wifi| wifi.ipv4.map(|ip| ip.to_string())),
            gateway: wifi.and_then(|wifi| wifi.gateway.map(|gateway| gateway.to_string())),
            vpn_active: wifi.is_some_and(|wifi| wifi.vpn_active),
            probe: None,
            last_login_ms: None,
            next_check_ms: None,
            tray_available: false,
            tray_state: tray_label(tray_state(state)).to_string(),
            keyring: KeyringStatusDto::default(),
            setup_reason,
            message: None,
        }
    }
}

pub fn tray_state(state: &AppState) -> TrayState {
    match state {
        AppState::Connected { .. } => TrayState::Connected,
        AppState::Authenticating { .. } => TrayState::Authenticating,
        AppState::Probing { .. } | AppState::PortalDetected { .. } => TrayState::Checking,
        AppState::AuthFailed { .. } | AppState::Error { .. } | AppState::Backoff { .. } => {
            TrayState::Error
        }
        AppState::Stopped => TrayState::Stopped,
        AppState::Disconnected | AppState::ForeignNetwork { .. } | AppState::NeedsSetup { .. } => {
            TrayState::Disconnected
        }
    }
}

pub fn tray_label(state: TrayState) -> &'static str {
    match state {
        TrayState::Connected => "connected",
        TrayState::AuthRequired => "auth-required",
        TrayState::Authenticating => "authenticating",
        TrayState::Checking => "checking",
        TrayState::Disconnected => "disconnected",
        TrayState::Stopped => "stopped",
        TrayState::Error => "error",
    }
}

pub fn tray_from_label(label: &str) -> TrayState {
    match label {
        "connected" => TrayState::Connected,
        "auth-required" => TrayState::AuthRequired,
        "authenticating" => TrayState::Authenticating,
        "checking" => TrayState::Checking,
        "stopped" => TrayState::Stopped,
        "error" => TrayState::Error,
        _ => TrayState::Disconnected,
    }
}

fn setup_label(reason: &SetupReason) -> String {
    format!("{reason:?}")
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialStatus {
    pub present: bool,
    pub username: Option<String>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_status_has_no_password_field() {
        let value = serde_json::to_value(CredentialStatus {
            present: true,
            username: Some("student".to_string()),
        })
        .expect("serialize");
        assert_eq!(value["present"], true);
        assert_eq!(value["username"], "student");
        assert!(value.get("password").is_none());
    }

    #[test]
    fn status_never_serializes_a_password() {
        let status = StatusSnapshot::default();
        let text = serde_json::to_string(&status).expect("serialize");
        assert!(!text.contains("password"));
    }
}
