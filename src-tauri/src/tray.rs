//! System tray: six state icons, a complete menu, and a safe fallback when no
//! watcher is available.

use std::sync::atomic::Ordering;

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::runtime::Runtime;
use crate::status::tray_label;
use konneva_state::TrayState;

pub fn build(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let status = MenuItem::with_id(app, "status", "Konneva — starting", false, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Open Dashboard", true, None::<&str>)?;
    let reauth = MenuItem::with_id(app, "reauth", "Reauthenticate Now", true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle", "Start Monitoring", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let help = MenuItem::with_id(app, "help", "Help", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[
            &status, &separator, &open, &reauth, &toggle, &settings, &help, &separator, &quit_item,
        ],
    )?;

    TrayIconBuilder::with_id("main")
        .icon(image_for(TrayState::Stopped))
        .tooltip("Konneva — stopped")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => open_expanded(app, None),
            "reauth" => send_event(app, konneva_state::Event::UserLoginNow),
            "toggle" => {
                let stopped = app
                    .state::<Runtime>()
                    .status
                    .read()
                    .map(|status| status.state == "Stopped")
                    .unwrap_or(true);
                send_event(
                    app,
                    if stopped {
                        konneva_state::Event::UserStart
                    } else {
                        konneva_state::Event::UserStop
                    },
                );
            }
            "settings" => open_expanded(app, Some("settings")),
            "help" => open_expanded(app, Some("help")),
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::window_mode::toggle_widget(tray.app_handle());
            }
        })
        .build(app)?;

    if let Some(runtime) = app.try_state::<Runtime>() {
        runtime.tray_available.store(true, Ordering::Release);
    }
    Ok(())
}

pub fn update(app: &AppHandle, state: TrayState) {
    let Some(tray) = app.tray_by_id("main") else {
        return;
    };
    let _ = tray.set_icon(Some(image_for(state)));
    let _ = tray.set_tooltip(Some(format!("Konneva — {}", tray_label(state))));
}

fn image_for(state: TrayState) -> Image<'static> {
    let bytes: &[u8] = match state {
        TrayState::Connected => include_bytes!("../icons/tray/tray-connected.png"),
        TrayState::AuthRequired => include_bytes!("../icons/tray/tray-auth-required.png"),
        TrayState::Authenticating => include_bytes!("../icons/tray/tray-authenticating.png"),
        TrayState::Checking => include_bytes!("../icons/tray/tray-checking.png"),
        TrayState::Disconnected => include_bytes!("../icons/tray/tray-disconnected.png"),
        TrayState::Stopped => include_bytes!("../icons/tray/tray-stopped.png"),
        TrayState::Error => include_bytes!("../icons/tray/tray-error.png"),
    };
    Image::from_bytes(bytes).expect("embedded tray icon is valid PNG")
}

fn open_expanded(app: &AppHandle, screen: Option<&str>) {
    if let Some(window) = app.get_webview_window("main") {
        // Show first so compositor-specific placement can see the window.
        let _ = window.show();
        let _ = crate::window_mode::set_mode(&window, true);
        let _ = window.set_focus();
    }
    let _ = app.emit("konneva://expand", true);
    if let Some(screen) = screen {
        let _ = app.emit("konneva://navigate", screen);
    }
}

fn send_event(app: &AppHandle, event: konneva_state::Event) {
    if let Some(runtime) = app.try_state::<Runtime>() {
        runtime.send(event);
    }
}

fn quit(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(runtime) = app.try_state::<Runtime>() {
            runtime.shutdown().await;
        }
        app.exit(0);
    });
}
