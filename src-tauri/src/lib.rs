//! Tauri shell bootstrap for Konneva.
//!
//! Phase 0.4 only proves the window, CSP and build wiring. The supervisor,
//! tray, IPC commands and autostart land in Phase 4; keep this file thin until
//! those pieces exist so the startup path stays easy to audit.

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // The shipped window starts hidden so the tray can show it lazily
            // (Phase 4). There is no tray yet, so a debug build opens it to keep
            // `cargo tauri dev` useful during the scaffold phase.
            #[cfg(debug_assertions)]
            if let Some(window) = app.get_webview_window("main") {
                window.show()?;
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start the Konneva desktop shell");
}
