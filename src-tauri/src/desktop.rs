//! Desktop-specific window integration.
//!
//! Wayland clients cannot place themselves, and tiling compositors ignore a
//! frameless window's requested size. On Hyprland we install a session-only
//! window rule before the window is created so the widget opens floating at the
//! bottom-right of the work area. Other desktops use the normal Tauri geometry
//! calls. Set `KONNEVA_DISABLE_HYPRLAND_RULE=1` to skip this integration.

pub const WIDGET_W: f64 = 392.0;
pub const WIDGET_H: f64 = 480.0;
pub const EXPANDED_W: f64 = 980.0;
pub const EXPANDED_H: f64 = 720.0;
pub const MARGIN: f64 = 16.0;

/// Register the widget as a floating window for this Hyprland session.
pub fn install_hyprland_rule() {
    #[cfg(target_os = "linux")]
    {
        if !is_hyprland() {
            return;
        }
        run_hyprctl(&["eval", &widget_rule()]);
    }
}

/// Re-apply the requested geometry after an expand/compact transition.
///
/// Tauri's own size/position calls still run; this only nudges Hyprland, which
/// is the compositor that cannot be driven through the Wayland protocol.
pub fn apply_hyprland_layout(expanded: bool) {
    #[cfg(target_os = "linux")]
    {
        if !is_hyprland() {
            return;
        }
        // Let Hyprland read the live monitor/window from its own state. This
        // avoids relying on Tauri monitor APIs that can return None on Wayland
        // before the first configure event.
        run_hyprctl(&["eval", &layout_script(expanded)]);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = expanded;
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn widget_rule() -> String {
    format!(
        r#"hl.window_rule({{ name = "konneva-widget", match = {{ class = "^(konneva)$" }}, float = true, size = {{ "{WIDGET_W}", "{WIDGET_H}" }}, move = {{ "(monitor_w-window_w-{MARGIN})", "(monitor_h-window_h-{MARGIN})" }} }})"#
    )
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn layout_script(expanded: bool) -> String {
    let (width, height) = if expanded {
        (EXPANDED_W, EXPANDED_H)
    } else {
        (WIDGET_W, WIDGET_H)
    };
    let placement = if expanded {
        "local x = mon.x + (sw - w) / 2\nlocal y = mon.y + (sh - h) / 2"
    } else {
        "local x = mon.x + sw - w - 16\nlocal y = mon.y + sh - h - 16"
    };
    let raise = if expanded {
        ""
    } else {
        "hl.dispatch(hl.dsp.window.bring_to_top({ window = win }))"
    };
    format!(
        r#"local win = hl.get_window("class:konneva")
if not win then return end
local mon = win.monitor or hl.get_active_monitor()
if not mon then return end
local sw, sh = mon.width / mon.scale, mon.height / mon.scale
local w, h = {width}, {height}
{placement}
hl.dispatch(hl.dsp.window.float({{ window = win, action = "on" }}))
hl.dispatch(hl.dsp.window.resize({{ window = win, x = w, y = h, relative = false }}))
hl.dispatch(hl.dsp.window.move({{ window = win, x = math.floor(x), y = math.floor(y) }}))
{raise}"#
    )
}

pub fn is_hyprland() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
            && std::env::var_os("KONNEVA_DISABLE_HYPRLAND_RULE").is_none()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

#[cfg(target_os = "linux")]
fn run_hyprctl(args: &[&str]) {
    match std::process::Command::new("hyprctl").args(args).output() {
        Ok(output) if !output.status.success() => {
            tracing::warn!(
                target: "konneva",
                "hyprctl {} failed: {}",
                args.first().copied().unwrap_or("?"),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(target: "konneva", "hyprctl unavailable: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_targets_the_app_class_and_compact_size() {
        // A rename of the Tauri class would silently stop the widget floating.
        let rule = widget_rule();
        assert!(rule.contains(r#"class = "^(konneva)$""#));
        assert!(rule.contains("float = true"));
        assert!(rule.contains(r#""392", "480""#));
        assert!(rule.contains("monitor_w-window_w-16"));
    }

    #[test]
    fn compact_script_anchors_to_the_monitor_bottom_right() {
        let script = layout_script(false);
        assert!(script.contains("local w, h = 392, 480"));
        assert!(script.contains("mon.x + sw - w - 16"));
        assert!(script.contains("mon.y + sh - h - 16"));
        // Hyprland treats an unknown action as a toggle; "on" is required or
        // expanding from a floating widget unfloats it.
        assert!(script.contains(r#"action = "on""#));
        assert!(script.contains("bring_to_top"));
    }

    #[test]
    fn expanded_script_uses_the_dashboard_size_and_centers() {
        let script = layout_script(true);
        assert!(script.contains("local w, h = 980, 720"));
        assert!(script.contains("mon.x + (sw - w) / 2"));
        assert!(script.contains("mon.y + (sh - h) / 2"));
    }
}
