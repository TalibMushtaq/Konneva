//! Tauri shell bootstrap for Konneva.
//!
//! The supervisor owns the reducer; the tray and window are thin clients of
//! the shared status snapshot. The webview never talks to a portal.

mod autostart;
mod commands;
mod config;
mod desktop;
mod logging;
mod registry;
mod runtime;
mod status;
mod supervisor;
mod tray;
mod window_mode;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use konneva_state::Event;
use konneva_vault::{
    CredentialVault, KeyringDiagnostics, OsKeyringVault, PlaintextFileVault, VaultError,
};
use tauri::{Emitter, Manager, WindowEvent};

use crate::config::ConfigStore;
use crate::registry::ProviderRegistry;
use crate::runtime::Runtime;
use crate::status::{StatusSnapshot, tray_from_label};
use crate::supervisor::SupervisorUpdate;

/// Select the plaintext vault and move any legacy keyring entries once.
///
/// The keyring is only read; an old entry is deleted after the plaintext file
/// verifies the same username and password, so a locked or failed migration
/// never strands the saved login.
fn initialize_vault(
    data_dir: &std::path::Path,
    profiles: &[konneva_types::Profile],
) -> (Arc<dyn CredentialVault>, KeyringDiagnostics) {
    let plaintext = PlaintextFileVault::new(data_dir.join("credentials.json"));
    if !profiles.is_empty()
        && let Ok(legacy) = OsKeyringVault::new_default()
    {
        let mut imported = 0usize;
        for profile in profiles {
            let reference = &profile.credential_ref;
            match plaintext.needs_legacy_import(reference) {
                Ok(false) => {
                    // Retry deletion if the keyring was locked when the user
                    // cleared the entry or when migration finished.
                    clear_legacy_credentials(&legacy, reference);
                    continue;
                }
                Ok(true) => {}
                Err(error) => {
                    tracing::warn!(
                        target: "konneva",
                        "skipping credential migration because the plaintext store is invalid: {error}"
                    );
                    break;
                }
            }

            match legacy.load(reference) {
                Ok(Some(credentials)) => {
                    if let Err(error) = plaintext.save(reference, &credentials) {
                        tracing::warn!(
                            target: "konneva",
                            "could not migrate legacy credentials to plaintext: {error}"
                        );
                        continue;
                    }
                    // The legacy entry is only removed after read-back succeeds.
                    clear_legacy_credentials(&legacy, reference);
                    imported += 1;
                }
                Ok(None) => {}
                Err(VaultError::Locked | VaultError::Unavailable) => {
                    tracing::warn!(
                        target: "konneva",
                        "legacy keyring is unavailable; credentials will need to be saved once"
                    );
                    break;
                }
                Err(error) => {
                    tracing::warn!(
                        target: "konneva",
                        "could not read legacy credentials for migration: {error}"
                    );
                }
            }
        }
        if imported > 0 {
            tracing::info!(
                target: "konneva",
                "migrated {imported} credential(s) from the OS keyring to plaintext storage"
            );
        }
    }

    let diagnostics = plaintext.diagnostics();
    (Arc::new(plaintext), diagnostics)
}

fn clear_legacy_credentials(legacy: &OsKeyringVault, reference: &konneva_types::CredRef) {
    if let Err(error) = legacy.clear(reference) {
        tracing::warn!(target: "konneva", "could not clear legacy credentials: {error}");
    }
}

pub fn run() {
    let autostart_flag = std::env::args().any(|arg| arg == "--autostart");
    let login_now_flag = std::env::args().any(|arg| arg == "--login-now");

    // Must run before Tauri creates the configured window: Hyprland evaluates
    // floating/size/move rules when a window is mapped, not when it is shown.
    desktop::install_hyprland_rule();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if args.iter().any(|arg| arg == "--login-now")
                && let Some(runtime) = app.try_state::<Runtime>()
            {
                runtime.send(Event::UserLoginNow);
            }
            crate::window_mode::show_widget(app);
        }))
        .setup(move |app| {
            setup(app, autostart_flag, login_now_flag)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Closing the dashboard must not stop the supervisor. Collapse
                // first so a later tray reveal is not stuck at dashboard size.
                api.prevent_close();
                window_mode::hide_to_tray(window.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::current_wifi,
            commands::scan_wifi,
            commands::start_monitoring,
            commands::stop_monitoring,
            commands::login_now,
            commands::test_login,
            commands::save_credentials,
            commands::clear_credentials,
            commands::get_credential_status,
            commands::list_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::list_providers,
            commands::get_settings,
            commands::set_settings,
            commands::get_autostart,
            commands::set_autostart,
            commands::get_hyprland_snippet,
            commands::get_log,
            commands::clear_log,
            commands::retry_keyring,
            commands::open_portal,
            commands::check_for_update,
            commands::open_release_page,
            commands::quit,
            window_mode::set_window_mode,
            window_mode::hide_window,
            window_mode::minimize_window,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the Konneva desktop shell");
}

fn setup(
    app: &mut tauri::App,
    autostart_flag: bool,
    login_now_flag: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = app.path().config_dir()?.join("konneva");
    let data_dir = app.path().local_data_dir()?.join("konneva");
    let config_store = ConfigStore::new(config_dir.join("config.json"));
    let loaded = config_store.load();
    let mut config = loaded.config;
    if config.install_id.trim().is_empty() {
        config.install_id = crate::config::generate_install_id();
        if let Err(error) = config_store.save(&config) {
            tracing::warn!(target: "konneva", "could not save the install ID: {error}");
        }
    }

    let log_path = data_dir.join("logs").join("konneva.log");
    let _ = logging::init(&log_path, &config.settings.log_level);
    if let Some(warning) = &loaded.warning {
        tracing::warn!(target: "konneva", "{}", warning.as_str());
    }

    let registry = Arc::new(ProviderRegistry::default());
    let (vault, initial_keyring) = initialize_vault(&data_dir, &config.profiles);

    let initial_status = StatusSnapshot {
        keyring: initial_keyring.into(),
        ..StatusSnapshot::default()
    };

    let status = Arc::new(std::sync::RwLock::new(initial_status));
    let config = Arc::new(tokio::sync::RwLock::new(config));
    let (updates_tx, mut updates_rx) = tokio::sync::mpsc::unbounded_channel();

    let monitor: Arc<dyn konneva_net::WifiMonitor> = {
        #[cfg(target_os = "linux")]
        {
            Arc::new(konneva_net::LinuxNmcliMonitor)
        }
        #[cfg(target_os = "windows")]
        {
            Arc::new(konneva_net::WindowsWifiMonitor)
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            Arc::new(konneva_net::UnsupportedWifiMonitor)
        }
    };

    let supervisor = tauri::async_runtime::block_on(async {
        supervisor::spawn(
            config.clone(),
            config_store.clone(),
            registry.clone(),
            vault.clone(),
            monitor,
            status.clone(),
            updates_tx,
        )
    });

    let autostart =
        autostart::Autostart::new(std::env::current_exe().unwrap_or_else(|_| "konneva".into()));

    app.manage(Runtime {
        config: config.clone(),
        config_store,
        registry,
        vault: vault.clone(),
        status: status.clone(),
        supervisor: Arc::new(supervisor),
        autostart,
        log_path,
        tray_available: Arc::new(AtomicBool::new(false)),
    });

    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        while let Some(update) = updates_rx.recv().await {
            match update {
                SupervisorUpdate::Status => {
                    let Some(runtime) = handle.try_state::<Runtime>() else {
                        continue;
                    };
                    let status = runtime
                        .status
                        .read()
                        .map(|status| status.clone())
                        .unwrap_or_default();
                    let mut status = status;
                    status.tray_available = runtime.tray_available();
                    if runtime.tray_available() {
                        tray::update(&handle, tray_from_label(&status.tray_state));
                    }
                    let _ = handle.emit("konneva://status", status);
                }
                SupervisorUpdate::Notification(message) => {
                    let _ = handle.emit("konneva://notification", message.as_str());
                }
            }
        }
    });

    let tray_ok = match tray::build(app.handle()) {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(target: "konneva", "tray unavailable: {error}");
            false
        }
    };

    if let Some(runtime) = app.try_state::<Runtime>() {
        runtime
            .tray_available
            .store(tray_ok, std::sync::atomic::Ordering::Release);
    }

    let should_show_window = !tray_ok
        || (!autostart_flag
            && (app
                .try_state::<Runtime>()
                .and_then(|runtime| {
                    runtime
                        .config
                        .try_read()
                        .ok()
                        .map(|config| config.profiles.is_empty())
                })
                .unwrap_or(true)
                || cfg!(debug_assertions)));

    if should_show_window {
        window_mode::show_widget(app.handle());
    }

    if let Some(runtime) = app.try_state::<Runtime>() {
        runtime.send(Event::UserStart);
        if login_now_flag {
            runtime.send(Event::UserLoginNow);
        }
    }

    Ok(())
}
