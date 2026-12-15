//! IPC commands. The webview only sees typed, safe values.

use konneva_state::Event;
use konneva_types::{Credentials, ExposeSecret, Profile};
use konneva_vault::{KeyringDiagnostics, OsKeyringVault};
use tauri::{AppHandle, State};

use crate::config::Settings;
use crate::logging;
use crate::registry::ProviderInfo;
use crate::runtime::Runtime;
use crate::status::{CredentialStatus, KeyringStatusDto, StatusSnapshot};

type CommandResult<T> = Result<T, String>;

#[derive(serde::Serialize)]
pub struct WifiNetworkDto {
    pub ssid: String,
    pub signal: Option<u8>,
    pub security: Option<String>,
    pub connected: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentWifiDto {
    pub ssid: Option<String>,
    pub ipv4: Option<String>,
    pub gateway: Option<String>,
    pub interface: String,
    pub is_default_route: bool,
    pub vpn_active: bool,
}

#[tauri::command]
pub async fn current_wifi() -> CommandResult<Option<CurrentWifiDto>> {
    konneva_net::current_wifi()
        .await
        .map(|snapshot| {
            snapshot.map(|snapshot| CurrentWifiDto {
                ssid: snapshot.ssid,
                ipv4: snapshot.ipv4.map(|ip| ip.to_string()),
                gateway: snapshot.gateway.map(|gateway| gateway.to_string()),
                interface: snapshot.interface,
                is_default_route: snapshot.is_default_route,
                vpn_active: snapshot.vpn_active,
            })
        })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn scan_wifi() -> CommandResult<Vec<WifiNetworkDto>> {
    konneva_net::scan_networks()
        .await
        .map(|networks| {
            networks
                .into_iter()
                .map(|network| WifiNetworkDto {
                    ssid: network.ssid,
                    signal: network.signal,
                    security: network.security,
                    connected: network.connected,
                })
                .collect()
        })
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_status(runtime: State<'_, Runtime>) -> StatusSnapshot {
    let mut status = runtime
        .status
        .read()
        .map(|status| status.clone())
        .unwrap_or_default();
    status.tray_available = runtime.tray_available();
    status
}

#[tauri::command]
pub fn start_monitoring(runtime: State<'_, Runtime>) {
    runtime.send(Event::UserStart);
}

#[tauri::command]
pub fn stop_monitoring(runtime: State<'_, Runtime>) {
    runtime.send(Event::UserStop);
}

#[tauri::command]
pub fn login_now(runtime: State<'_, Runtime>) {
    runtime.send(Event::UserLoginNow);
}

#[tauri::command]
pub fn test_login(runtime: State<'_, Runtime>) {
    // One attempt only; the supervisor's login gate and reducer enforce it.
    runtime.send(Event::UserLoginNow);
}

#[tauri::command]
pub async fn save_credentials(
    runtime: State<'_, Runtime>,
    profile_id: String,
    username: String,
    password: String,
) -> CommandResult<()> {
    let profile = find_profile(&runtime, &profile_id)?;
    if username.trim().is_empty() {
        return Err("username must not be empty".to_string());
    }

    let credentials = Credentials::new(username, password);
    let vault = runtime.vault.clone();
    let reference = profile.credential_ref.clone();
    let diagnostics = tokio::task::spawn_blocking(move || {
        vault.save(&reference, &credentials)?;
        Ok::<_, konneva_vault::VaultError>(vault.diagnostics())
    })
    .await
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())?;

    update_keyring(&runtime, diagnostics);
    runtime.send(Event::CredentialsChanged);
    Ok(())
}

#[tauri::command]
pub async fn clear_credentials(
    runtime: State<'_, Runtime>,
    profile_id: String,
) -> CommandResult<()> {
    let profile = find_profile(&runtime, &profile_id)?;
    let vault = runtime.vault.clone();
    let reference = profile.credential_ref.clone();
    let diagnostics = tokio::task::spawn_blocking(move || {
        vault.clear(&reference)?;
        // The plaintext clear prevents a later re-import even when the keyring
        // cannot be opened now. Startup retries removal when it is available.
        match OsKeyringVault::new_default() {
            Ok(legacy) => crate::clear_legacy_credentials(&legacy, &reference),
            Err(error) => {
                tracing::warn!(target: "konneva", "could not open legacy keyring for cleanup: {error}");
            }
        }
        Ok::<_, konneva_vault::VaultError>(vault.diagnostics())
    })
    .await
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())?;

    update_keyring(&runtime, diagnostics);
    runtime.send(Event::CredentialsChanged);
    Ok(())
}

#[tauri::command]
pub async fn get_credential_status(
    runtime: State<'_, Runtime>,
    profile_id: String,
) -> CommandResult<CredentialStatus> {
    let profile = find_profile(&runtime, &profile_id)?;
    let vault = runtime.vault.clone();
    let reference = profile.credential_ref.clone();
    tokio::task::spawn_blocking(move || match vault.load(&reference) {
        Ok(Some(credentials)) => CredentialStatus {
            present: true,
            username: Some(credentials.username.expose_secret().to_string()),
        },
        Ok(None) => CredentialStatus::default(),
        Err(_) => CredentialStatus::default(),
    })
    .await
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn list_profiles(runtime: State<'_, Runtime>) -> CommandResult<Vec<Profile>> {
    Ok(runtime.config.read().await.profiles.clone())
}

#[tauri::command]
pub async fn save_profile(
    runtime: State<'_, Runtime>,
    profile: Profile,
) -> CommandResult<Vec<Profile>> {
    if profile.id.trim().is_empty() {
        return Err("profile id must not be empty".to_string());
    }
    let provider = runtime
        .registry
        .get(&profile.provider)
        .ok_or_else(|| "unknown provider".to_string())?;
    provider
        .validate_config(&profile.provider_config)
        .map_err(|error| error.to_string())?;

    let profiles = {
        let mut config = runtime.config.write().await;
        if let Some(existing) = config
            .profiles
            .iter_mut()
            .find(|existing| existing.id == profile.id)
        {
            *existing = profile;
        } else {
            config.profiles.push(profile);
        }
        config.validate().map_err(|error| error.to_string())?;
        runtime
            .config_store
            .save(&config)
            .map_err(|error| error.to_string())?;
        config.profiles.clone()
    };

    runtime.send(Event::ProfilesChanged(profiles.clone()));
    Ok(profiles)
}

#[tauri::command]
pub async fn delete_profile(
    runtime: State<'_, Runtime>,
    profile_id: String,
) -> CommandResult<Vec<Profile>> {
    let profiles = {
        let mut config = runtime.config.write().await;
        config.profiles.retain(|profile| profile.id != profile_id);
        runtime
            .config_store
            .save(&config)
            .map_err(|error| error.to_string())?;
        config.profiles.clone()
    };
    runtime.send(Event::ProfilesChanged(profiles.clone()));
    Ok(profiles)
}

#[tauri::command]
pub fn list_providers(runtime: State<'_, Runtime>) -> Vec<ProviderInfo> {
    runtime.registry.list()
}

#[tauri::command]
pub async fn get_settings(runtime: State<'_, Runtime>) -> CommandResult<Settings> {
    Ok(runtime.config.read().await.settings.clone())
}

#[tauri::command]
pub async fn set_settings(
    runtime: State<'_, Runtime>,
    settings: Settings,
) -> CommandResult<Settings> {
    {
        let mut config = runtime.config.write().await;
        let previous_start = config.settings.start_at_login;
        config.settings = settings.clone();
        config.validate().map_err(|error| error.to_string())?;
        runtime
            .config_store
            .save(&config)
            .map_err(|error| error.to_string())?;

        if previous_start != settings.start_at_login {
            if settings.start_at_login {
                runtime
                    .autostart
                    .enable()
                    .map_err(|error| error.to_string())?;
            } else {
                runtime
                    .autostart
                    .disable()
                    .map_err(|error| error.to_string())?;
            }
        }
    }
    Ok(settings)
}

#[tauri::command]
pub fn get_autostart(runtime: State<'_, Runtime>) -> bool {
    runtime.autostart.is_enabled()
}

#[tauri::command]
pub fn set_autostart(runtime: State<'_, Runtime>, enabled: bool) -> CommandResult<bool> {
    if enabled {
        runtime
            .autostart
            .enable()
            .map_err(|error| error.to_string())?;
    } else {
        runtime
            .autostart
            .disable()
            .map_err(|error| error.to_string())?;
    }
    let actual = runtime.autostart.is_enabled();
    if actual != enabled {
        return Err("autostart read-back did not match the requested state".to_string());
    }
    Ok(actual)
}

#[tauri::command]
pub fn get_hyprland_snippet(runtime: State<'_, Runtime>) -> String {
    runtime.autostart.hyprland_snippet()
}

#[tauri::command]
pub fn get_log(runtime: State<'_, Runtime>) -> Vec<String> {
    logging::tail(&runtime.log_path, 300)
}

#[tauri::command]
pub fn clear_log(runtime: State<'_, Runtime>) -> CommandResult<()> {
    logging::clear(&runtime.log_path).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn retry_keyring(runtime: State<'_, Runtime>) -> CommandResult<KeyringStatusDto> {
    let vault = runtime.vault.clone();
    let diagnostics = tokio::task::spawn_blocking(move || vault.retry())
        .await
        .map_err(|error| error.to_string())?;
    update_keyring(&runtime, diagnostics.clone());
    Ok(diagnostics.into())
}

#[derive(serde::Serialize)]
pub struct UpdateInfoDto {
    pub version: String,
    pub url: String,
}

#[tauri::command]
pub async fn check_for_update() -> Option<UpdateInfoDto> {
    konneva_net::check_for_update()
        .await
        .map(|update| UpdateInfoDto {
            version: update.version,
            url: update.url,
        })
}

#[tauri::command]
pub fn open_release_page(version: String) -> CommandResult<()> {
    let version =
        semver::Version::parse(&version).map_err(|_| "invalid update version".to_string())?;
    let url = format!("https://github.com/TalibMushtaq/Konneva/releases/tag/v{version}");
    open_external(&url).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_portal(runtime: State<'_, Runtime>, profile_id: String) -> CommandResult<()> {
    let profile = find_profile(&runtime, &profile_id)?;
    let host = profile
        .provider_config
        .get_str("portalHost")
        .ok_or_else(|| "profile has no portal host".to_string())?;
    let port = profile
        .provider_config
        .get_u16("portalPort")
        .unwrap_or(8090);
    let url = portal_url(host, port).ok_or_else(|| "invalid portal host".to_string())?;
    open_external(&url).map_err(|error| error.to_string())
}

fn portal_url(host: &str, port: u16) -> Option<String> {
    let ip: std::net::Ipv4Addr = host.parse().ok()?;
    if !(ip.is_private() || ip.is_link_local() || ip.is_loopback()) {
        return None;
    }
    Some(format!("http://{ip}:{port}/"))
}

#[tauri::command]
pub fn quit(app: AppHandle, runtime: State<'_, Runtime>) {
    let supervisor = runtime.supervisor.clone();
    tauri::async_runtime::spawn(async move {
        supervisor.shutdown().await;
        app.exit(0);
    });
}

fn find_profile(runtime: &Runtime, profile_id: &str) -> CommandResult<Profile> {
    runtime
        .config
        .try_read()
        .ok()
        .and_then(|config| {
            config
                .profiles
                .iter()
                .find(|profile| profile.id == profile_id)
                .cloned()
        })
        .ok_or_else(|| "profile not found".to_string())
}

fn update_keyring(runtime: &Runtime, diagnostics: KeyringDiagnostics) {
    if let Ok(mut status) = runtime.status.write() {
        status.keyring = diagnostics.into();
    }
}

fn open_external(url: &str) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn()?;
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = url;
        return Err(std::io::Error::other("opening a browser is unsupported"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_status_serializes_without_a_password() {
        let value = serde_json::to_value(CredentialStatus {
            present: true,
            username: Some("student".to_string()),
        })
        .expect("serialize");
        assert!(value.get("password").is_none());
    }

    #[test]
    fn status_snapshot_contains_no_password() {
        let value = serde_json::to_value(StatusSnapshot::default()).expect("serialize");
        assert!(value.get("password").is_none());
    }

    #[test]
    fn now_ms_is_nonzero() {
        assert!(crate::status::now_ms() > 0);
    }

    #[test]
    fn portal_url_only_accepts_private_literal_hosts() {
        assert_eq!(
            portal_url("192.168.1.1", 8090).as_deref(),
            Some("http://192.168.1.1:8090/")
        );
        assert!(portal_url("example.com", 8090).is_none());
        assert!(portal_url("203.0.113.10", 8090).is_none());
    }
}
