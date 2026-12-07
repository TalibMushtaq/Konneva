//! Widget-window sizing and placement.
//!
//! The main window is a frameless flyout anchored to the bottom-right of the
//! monitor work area. "Expand" grows it into the full dashboard and centers it.
//! Wayland/Hyprland needs a little help; see [`crate::desktop`].

use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewWindow};

pub use crate::desktop::{EXPANDED_H, EXPANDED_W, MARGIN, WIDGET_H, WIDGET_W};

pub fn show_widget(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    // Show first: Hyprland's Lua lookup cannot see an unmapped window, so a
    // resize/placement before show would be a no-op after an expanded hide.
    let _ = window.show();
    let _ = set_mode(&window, false);
    let _ = window.set_focus();
    // The tray can re-show a window that was hidden while expanded. Tell the
    // webview to render the compact widget again, not just resize the window.
    let _ = app.emit("konneva://expand", false);
}

pub fn toggle_widget(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    } else {
        show_widget(app);
    }
}

pub fn set_mode(window: &WebviewWindow, expanded: bool) -> tauri::Result<()> {
    // On Hyprland the compositor owns floating geometry. Mixing Tauri's
    // Wayland resize with the Lua dispatch can leave the window tiled, so use
    // one path there and let the compositor do the whole transition.
    if crate::desktop::is_hyprland() {
        // Best-effort z-order hint; Hyprland may ignore it, so the Lua script
        // also raises the compact widget explicitly.
        let _ = window.set_always_on_top(!expanded);
        crate::desktop::apply_hyprland_layout(expanded);
        return Ok(());
    }

    // Keep the size error to return to the caller, but never let a Wayland
    // no-op (center/always-on-top) stop the resize below.
    let size = window.set_size(if expanded {
        LogicalSize::new(EXPANDED_W, EXPANDED_H)
    } else {
        LogicalSize::new(WIDGET_W, WIDGET_H)
    });
    if expanded {
        let _ = window.set_always_on_top(false);
        let _ = window.center();
    } else {
        let _ = window.set_always_on_top(true);
        let _ = position_widget(window);
    }
    // Hyprland ignores client-side placement on Wayland, so nudge it after the
    // Tauri calls. This is a no-op on every other platform.
    crate::desktop::apply_hyprland_layout(expanded);
    size
}

fn position_widget(window: &WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = window.current_monitor()? else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let size = window.outer_size()?;
    let margin = (MARGIN * scale).round() as i32;
    let x = area.position.x + area.size.width as i32 - size.width as i32 - margin;
    let y = area.position.y + area.size.height as i32 - size.height as i32 - margin;
    window.set_position(PhysicalPosition::new(x, y))
}

#[tauri::command]
pub fn set_window_mode(app: AppHandle, expanded: bool) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window is missing".to_string())?;
    set_mode(&window, expanded).map_err(|error| error.to_string())
}

/// Collapse to the compact widget before hiding.
///
/// A hidden Wayland window cannot be moved by the compositor until it maps
/// again. Restoring the compact geometry while it is still visible avoids a
/// full-size or centered window appearing on the next tray reveal.
pub fn hide_to_tray(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = set_mode(&window, false);
    let _ = app.emit("konneva://expand", false);
    let _ = window.hide();
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    hide_to_tray(&app);
}

#[tauri::command]
pub fn minimize_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.minimize();
    }
}
