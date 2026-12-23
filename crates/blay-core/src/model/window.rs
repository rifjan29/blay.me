use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::settings::{
    WIDGET_HEIGHT_LOGICAL, WIDGET_WIDTH_DEFAULT, WIDGET_WIDTH_MAX, WIDGET_WIDTH_MIN,
};

/// The logical windows of the desktop app. Tray is not a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowKind {
    Main,
    Widget,
    Relax,
    Pet,
}

impl WindowKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Widget => "widget",
            Self::Relax => "relax",
            Self::Pet => "pet",
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "main" => Some(Self::Main),
            "widget" => Some(Self::Widget),
            "relax" => Some(Self::Relax),
            "pet" => Some(Self::Pet),
            _ => None,
        }
    }
}

impl fmt::Display for WindowKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl FromStr for WindowKind {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::from_label(value).ok_or(())
    }
}

// ---------------------------------------------------------------------------
// Widget visibility as a set of independent hide reasons (ADR-0006).
// The widget is visible if and only if the set is empty.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HideReason {
    TrayOnly,
    Manual,
    Fullscreen,
    DashboardOrRelaxOpen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HiddenReasons(u8);

impl HiddenReasons {
    const TRAY_ONLY: u8 = 1 << 0;
    const MANUAL: u8 = 1 << 1;
    const FULLSCREEN: u8 = 1 << 2;
    const DASHBOARD_OR_RELAX_OPEN: u8 = 1 << 3;

    pub const fn new() -> Self {
        Self(0)
    }

    const fn bit(reason: HideReason) -> u8 {
        match reason {
            HideReason::TrayOnly => Self::TRAY_ONLY,
            HideReason::Manual => Self::MANUAL,
            HideReason::Fullscreen => Self::FULLSCREEN,
            HideReason::DashboardOrRelaxOpen => Self::DASHBOARD_OR_RELAX_OPEN,
        }
    }

    pub fn insert(&mut self, reason: HideReason) {
        self.0 |= Self::bit(reason);
    }

    pub fn remove(&mut self, reason: HideReason) {
        self.0 &= !Self::bit(reason);
    }

    pub const fn contains(self, reason: HideReason) -> bool {
        self.0 & Self::bit(reason) != 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn reasons(self) -> Vec<HideReason> {
        [
            HideReason::TrayOnly,
            HideReason::Manual,
            HideReason::Fullscreen,
            HideReason::DashboardOrRelaxOpen,
        ]
        .into_iter()
        .filter(|reason| self.contains(*reason))
        .collect()
    }
}

// ---------------------------------------------------------------------------
// Pure multi-monitor geometry validation for the widget and dashboard.
// Tauri adapters convert these physical rectangles to/from window APIs.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    pub name: Option<String>,
    /// Work-area origin in physical pixels (may be negative).
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub is_primary: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SavedWindowState {
    /// Physical outer-position origin and physical inner size.
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub monitor_name: Option<String>,
    pub scale_factor: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub monitor_name: Option<String>,
    pub scale_factor: f64,
}

fn clamp_i32(value: i64, low: i64, high: i64) -> i32 {
    let high = high.max(low);
    value.clamp(low, high) as i32
}

fn select_monitor<'a>(
    saved: Option<&SavedWindowState>,
    monitors: &'a [MonitorInfo],
) -> Option<&'a MonitorInfo> {
    if monitors.is_empty() {
        return None;
    }
    if let Some(saved) = saved {
        if let Some(name) = saved.monitor_name.as_deref() {
            if let Some(matched) = monitors
                .iter()
                .find(|monitor| monitor.name.as_deref() == Some(name))
            {
                return Some(matched);
            }
            // The saved monitor disappeared: fall back to the primary monitor.
            return Some(primary_or_first(monitors));
        }
        // Monitors without names (some X11/Wayland setups): use the monitor
        // that contains the saved origin, otherwise treat it as missing.
        if let Some(containing) = monitors.iter().find(|monitor| {
            let (x, y) = (saved.x as i64, saved.y as i64);
            x >= i64::from(monitor.x)
                && x < i64::from(monitor.x) + i64::from(monitor.width)
                && y >= i64::from(monitor.y)
                && y < i64::from(monitor.y) + i64::from(monitor.height)
        }) {
            return Some(containing);
        }
    }
    Some(primary_or_first(monitors))
}

fn primary_or_first(monitors: &[MonitorInfo]) -> &MonitorInfo {
    monitors
        .iter()
        .find(|monitor| monitor.is_primary)
        .unwrap_or(&monitors[0])
}

fn default_scale(
    monitors: &[MonitorInfo],
    saved: Option<&SavedWindowState>,
) -> (f64, Option<String>) {
    if let Some(monitor) = monitors
        .iter()
        .find(|monitor| monitor.is_primary)
        .or_else(|| monitors.first())
    {
        (monitor.scale_factor.max(0.25), monitor.name.clone())
    } else if let Some(saved) = saved {
        (saved.scale_factor.max(0.25), saved.monitor_name.clone())
    } else {
        (1.0, None)
    }
}

/// Restores the floating widget rectangle.
///
/// - Width is stored logically (320–640 px); `width_override` (resize drag or
///   preset) replaces the saved logical width.
/// - If the saved monitor no longer exists, the widget moves to the primary
///   monitor with the same logical width and a top-right default position.
/// - Otherwise the widget is clamped so its full rectangle stays on the
///   selected monitor's work area (never under a top bar or dock).
/// - `restore_position = false` (e.g. Wayland, where the compositor owns
///   placement) keeps the saved size/scale/monitor but ignores the saved
///   origin, falling back to the default top-right position.
#[allow(clippy::too_many_arguments)]
pub fn resolve_widget_rect(
    saved: Option<&SavedWindowState>,
    monitors: &[MonitorInfo],
    width_override: Option<f64>,
    width_min: f64,
    width_max: f64,
    height_logical: f64,
    margin: i32,
    restore_position: bool,
) -> PhysicalRect {
    let (fallback_scale, fallback_name) = default_scale(monitors, saved);
    let selected = select_monitor(saved, monitors);
    let monitor_found = match (selected, saved) {
        (Some(monitor), Some(state)) => match state.monitor_name.as_deref() {
            Some(name) => monitor.name.as_deref() == Some(name),
            None => {
                let (x, y) = (i64::from(state.x), i64::from(state.y));
                x >= i64::from(monitor.x)
                    && x < i64::from(monitor.x) + i64::from(monitor.width)
                    && y >= i64::from(monitor.y)
                    && y < i64::from(monitor.y) + i64::from(monitor.height)
            }
        },
        (Some(_), None) => true,
        _ => false,
    };

    let monitor_scale = selected
        .map(|monitor| monitor.scale_factor.max(0.25))
        .unwrap_or(fallback_scale);

    let saved_logical = saved
        .map(|state| f64::from(state.width) / state.scale_factor.max(0.25))
        .unwrap_or(WIDGET_WIDTH_DEFAULT);
    let logical_width = width_override
        .unwrap_or(saved_logical)
        .clamp(width_min, width_max);
    let scale = if width_override.is_some() || !monitor_found {
        monitor_scale
    } else {
        saved
            .map(|state| state.scale_factor.max(0.25))
            .unwrap_or(monitor_scale)
    };

    let mut physical_width = (logical_width * scale).round().max(1.0) as u32;
    let mut physical_height = (height_logical * scale).round().max(1.0) as u32;

    let Some(monitor) = selected else {
        // No monitor information at all: keep the window on-screen at origin.
        let x = margin.max(0);
        return PhysicalRect {
            x,
            y: x,
            width: physical_width,
            height: physical_height,
            monitor_name: fallback_name,
            scale_factor: scale,
        };
    };

    let margin = i64::from(margin.max(0));
    let avail_width = (i64::from(monitor.width) - 2 * margin).max(1) as u32;
    let avail_height = (i64::from(monitor.height) - 2 * margin).max(1) as u32;
    physical_width = physical_width.min(avail_width).max(1);
    physical_height = physical_height.min(avail_height).max(1);
    let saved_position = if restore_position { saved } else { None };

    let (x, y) = match (saved_position, monitor_found) {
        (Some(state), true) if width_override.is_none() => {
            let low_x = i64::from(monitor.x) + margin;
            let high_x = i64::from(monitor.x) + i64::from(monitor.width)
                - margin
                - i64::from(physical_width);
            let low_y = i64::from(monitor.y) + margin;
            let high_y = i64::from(monitor.y) + i64::from(monitor.height)
                - margin
                - i64::from(physical_height);
            (
                clamp_i32(i64::from(state.x), low_x, high_x),
                clamp_i32(i64::from(state.y), low_y, high_y),
            )
        }
        _ => {
            // Default: top-right of the monitor with a margin (or keep the
            // clamped current position when the monitor is still attached).
            let (base_x, base_y) = match (saved_position, monitor_found) {
                (Some(state), true) => (i64::from(state.x), i64::from(state.y)),
                (Some(state), false) if state.monitor_name.is_some() => {
                    let top_right = i64::from(monitor.x) + i64::from(monitor.width)
                        - margin
                        - i64::from(physical_width);
                    (
                        top_right.max(i64::from(monitor.x) + margin),
                        i64::from(monitor.y) + margin,
                    )
                }
                _ => (
                    i64::from(monitor.x) + i64::from(monitor.width)
                        - margin
                        - i64::from(physical_width),
                    i64::from(monitor.y) + margin,
                ),
            };
            let low_x = i64::from(monitor.x) + margin;
            let high_x = i64::from(monitor.x) + i64::from(monitor.width)
                - margin
                - i64::from(physical_width);
            let low_y = i64::from(monitor.y) + margin;
            let high_y = i64::from(monitor.y) + i64::from(monitor.height)
                - margin
                - i64::from(physical_height);
            (
                clamp_i32(base_x, low_x, high_x),
                clamp_i32(base_y, low_y, high_y),
            )
        }
    };

    PhysicalRect {
        x,
        y,
        width: physical_width,
        height: physical_height,
        monitor_name: monitor.name.clone(),
        scale_factor: scale,
    }
}

/// Restores the dashboard rectangle. Window dimensions are clamped to the
/// target monitor's work area so the title bar is never placed off-screen or
/// under a panel. When the saved monitor is gone, or
/// `restore_position = false` (Wayland compositor-owned placement), the window
/// is centered on the selected monitor.
#[allow(clippy::too_many_arguments)]
pub fn resolve_main_rect(
    saved: Option<&SavedWindowState>,
    monitors: &[MonitorInfo],
    default_logical_width: f64,
    default_logical_height: f64,
    min_logical_width: f64,
    min_logical_height: f64,
    margin: i32,
    restore_position: bool,
) -> PhysicalRect {
    let (fallback_scale, fallback_name) = default_scale(monitors, saved);
    let selected = select_monitor(saved, monitors);
    let monitor_scale = selected
        .map(|monitor| monitor.scale_factor.max(0.25))
        .unwrap_or(fallback_scale);
    let monitor_found = match (selected, saved) {
        (Some(monitor), Some(state)) => state.monitor_name.as_deref() == monitor.name.as_deref(),
        (Some(_), None) => true,
        _ => false,
    };

    let (desired_logical_w, desired_logical_h) = saved
        .map(|state| {
            let scale = state.scale_factor.max(0.25);
            (
                f64::from(state.width) / scale,
                f64::from(state.height) / scale,
            )
        })
        .unwrap_or((default_logical_width, default_logical_height));
    let scale = monitor_scale;
    let margin = i64::from(margin.max(0));

    let Some(monitor) = selected else {
        // No real monitor data (should not happen on desktop OSes).
        let width = (desired_logical_w.min(default_logical_width) * scale)
            .round()
            .max(1.0) as u32;
        let height = (desired_logical_h.min(default_logical_height) * scale)
            .round()
            .max(1.0) as u32;
        return PhysicalRect {
            x: margin as i32,
            y: margin as i32,
            width,
            height,
            monitor_name: fallback_name,
            scale_factor: scale,
        };
    };

    let avail_w = (i64::from(monitor.width) - 2 * margin).max(1) as u32;
    let avail_h = (i64::from(monitor.height) - 2 * margin).max(1) as u32;
    let min_w = ((min_logical_width * scale).round() as u32)
        .min(avail_w)
        .max(1);
    let min_h = ((min_logical_height * scale).round() as u32)
        .min(avail_h)
        .max(1);
    let mut width = (desired_logical_w * scale).round().max(1.0) as u32;
    let mut height = (desired_logical_h * scale).round().max(1.0) as u32;
    width = width.clamp(min_w, avail_w);
    height = height.clamp(min_h, avail_h);
    let saved_position = if restore_position { saved } else { None };

    let (x, y) = match (saved_position, monitor_found) {
        (Some(state), true) => {
            let low_x = i64::from(monitor.x) + margin;
            let high_x =
                i64::from(monitor.x) + i64::from(monitor.width) - margin - i64::from(width);
            let low_y = i64::from(monitor.y) + margin;
            let high_y =
                i64::from(monitor.y) + i64::from(monitor.height) - margin - i64::from(height);
            (
                clamp_i32(i64::from(state.x), low_x, high_x),
                clamp_i32(i64::from(state.y), low_y, high_y),
            )
        }
        _ => {
            let x = i64::from(monitor.x) + (i64::from(monitor.width) - i64::from(width)) / 2;
            let y = i64::from(monitor.y) + (i64::from(monitor.height) - i64::from(height)) / 2;
            (x as i32, y as i32)
        }
    };

    PhysicalRect {
        x,
        y,
        width,
        height,
        monitor_name: monitor.name.clone(),
        scale_factor: scale,
    }
}

/// Convenience wrapper using the product defaults for the widget.
pub fn resolve_widget_rect_defaults(
    saved: Option<&SavedWindowState>,
    monitors: &[MonitorInfo],
    width_override: Option<f64>,
) -> PhysicalRect {
    resolve_widget_rect(
        saved,
        monitors,
        width_override,
        WIDGET_WIDTH_MIN,
        WIDGET_WIDTH_MAX,
        WIDGET_HEIGHT_LOGICAL,
        24,
        true,
    )
}

/// Default desktop-pet window size in logical pixels.
pub const PET_WINDOW_SIZE_LOGICAL: f64 = 128.0;
/// Minimum physical pixels of the pet window that must remain inside a monitor
/// even during intentional screen-edge peeking. Guarantees the mascot can
/// never be moved completely off-screen.
pub const PET_MIN_VISIBLE_LOGICAL: f64 = 18.0;

/// Pure desktop-pet window position resolver.
///
/// Coordinates are physical pixels. When `allow_partial` is false (normal
/// roaming and drag), the whole pet window is clamped inside the selected
/// monitor's work area. When `allow_partial` is true (screen-edge peeks), the
/// window may hang off an edge but at least `min_visible` pixels stay on the
/// monitor. The monitor is chosen by the window's centre, falling back to the
/// containing monitor and finally the primary monitor.
pub fn resolve_pet_position(
    desired_x: i32,
    desired_y: i32,
    width: u32,
    height: u32,
    monitors: &[MonitorInfo],
    allow_partial: bool,
    min_visible: i32,
) -> PhysicalRect {
    let width = width.max(1);
    let height = height.max(1);
    let Some(primary) = primary_or_first_opt(monitors) else {
        return PhysicalRect {
            x: desired_x,
            y: desired_y,
            width,
            height,
            monitor_name: None,
            scale_factor: 1.0,
        };
    };
    let center_x = i64::from(desired_x) + i64::from(width) / 2;
    let center_y = i64::from(desired_y) + i64::from(height) / 2;
    let monitor = monitors
        .iter()
        .find(|monitor| {
            center_x >= i64::from(monitor.x)
                && center_x < i64::from(monitor.x) + i64::from(monitor.width)
                && center_y >= i64::from(monitor.y)
                && center_y < i64::from(monitor.y) + i64::from(monitor.height)
        })
        .or_else(|| {
            monitors.iter().find(|monitor| {
                i64::from(desired_x) >= i64::from(monitor.x)
                    && i64::from(desired_x) < i64::from(monitor.x) + i64::from(monitor.width)
                    && i64::from(desired_y) >= i64::from(monitor.y)
                    && i64::from(desired_y) < i64::from(monitor.y) + i64::from(monitor.height)
            })
        })
        .unwrap_or(primary);

    let mon_left = i64::from(monitor.x);
    let mon_top = i64::from(monitor.y);
    let mon_right = mon_left + i64::from(monitor.width);
    let mon_bottom = mon_top + i64::from(monitor.height);
    let visible = i64::from(min_visible.max(2)).min(i64::from(width.min(height)));

    let (low_x, high_x, low_y, high_y) = if allow_partial {
        (
            mon_left - i64::from(width) + visible,
            mon_right - visible,
            mon_top - i64::from(height) + visible,
            mon_bottom - visible,
        )
    } else {
        (
            mon_left,
            (mon_right - i64::from(width)).max(mon_left),
            mon_top,
            (mon_bottom - i64::from(height)).max(mon_top),
        )
    };

    PhysicalRect {
        x: clamp_i32(i64::from(desired_x), low_x, high_x),
        y: clamp_i32(i64::from(desired_y), low_y, high_y),
        width,
        height,
        monitor_name: monitor.name.clone(),
        scale_factor: monitor.scale_factor.max(0.25),
    }
}

fn primary_or_first_opt(monitors: &[MonitorInfo]) -> Option<&MonitorInfo> {
    if monitors.is_empty() {
        return None;
    }
    Some(primary_or_first(monitors))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(
        name: &str,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        scale: f64,
        primary: bool,
    ) -> MonitorInfo {
        MonitorInfo {
            name: Some(name.to_owned()),
            x,
            y,
            width,
            height,
            scale_factor: scale,
            is_primary: primary,
        }
    }

    fn two_monitors() -> Vec<MonitorInfo> {
        vec![
            monitor("eDP-1", 0, 0, 1920, 1080, 1.0, true),
            monitor("HDMI-1", 1920, 0, 2560, 1440, 1.0, false),
        ]
    }

    #[test]
    fn only_known_window_labels_are_accepted() {
        assert_eq!(WindowKind::from_label("main"), Some(WindowKind::Main));
        assert_eq!(WindowKind::from_label("widget"), Some(WindowKind::Widget));
        assert_eq!(WindowKind::from_label("relax"), Some(WindowKind::Relax));
        assert_eq!(WindowKind::from_label("pet"), Some(WindowKind::Pet));
        assert_eq!(WindowKind::from_label("settings"), None);
        assert_eq!(WindowKind::from_label("MAIN"), None);
    }

    #[test]
    fn pet_position_is_clamped_inside_the_active_monitor() {
        let monitors = two_monitors();
        let rect = resolve_pet_position(-400, 5000, 128, 128, &monitors, false, 18);
        assert_eq!((rect.x, rect.y), (0, 1080 - 128));
        assert_eq!(rect.monitor_name.as_deref(), Some("eDP-1"));

        let rect = resolve_pet_position(2000, 100, 128, 128, &monitors, false, 18);
        assert_eq!((rect.x, rect.y), (2000, 100));
        assert_eq!(rect.monitor_name.as_deref(), Some("HDMI-1"));

        // Off every monitor: falls back to the primary monitor.
        let rect = resolve_pet_position(9000, 500, 128, 128, &monitors, false, 18);
        assert_eq!(rect.x, 1920 - 128);
        assert_eq!(rect.y, 500);
        assert_eq!(rect.monitor_name.as_deref(), Some("eDP-1"));

        // Centre inside the secondary monitor, but beyond its right edge.
        let rect = resolve_pet_position(4400, 300, 128, 128, &monitors, false, 18);
        assert_eq!(rect.x, 1920 + 2560 - 128);
        assert_eq!(rect.y, 300);
        assert_eq!(rect.monitor_name.as_deref(), Some("HDMI-1"));
    }

    #[test]
    fn pet_edge_peek_keeps_a_visible_sliver_on_screen() {
        let monitors = two_monitors();
        // Mostly hidden above the top edge: only 18 px remains visible.
        let peek = resolve_pet_position(400, -1000, 128, 128, &monitors, true, 18);
        assert_eq!(peek.y, -128 + 18);
        assert_eq!(peek.x, 400);
        // Fully hidden requests are still clamped to the minimum sliver.
        let right = resolve_pet_position(9999, 300, 128, 128, &monitors, true, 18);
        assert_eq!(right.x, 1920 - 18);
        // Normal mode still requires the entire window on-screen. With its
        // contact point on the primary monitor, it is clamped to that edge.
        let normal = resolve_pet_position(1800, 300, 128, 128, &monitors, false, 18);
        assert_eq!(normal.x, 1920 - 128);
        assert_eq!(normal.monitor_name.as_deref(), Some("eDP-1"));
    }

    #[test]
    fn hidden_reason_set_controls_visibility_independently() {
        let mut reasons = HiddenReasons::new();
        assert!(reasons.is_empty());

        reasons.insert(HideReason::Manual);
        reasons.insert(HideReason::TrayOnly);
        reasons.insert(HideReason::Manual);
        assert!(!reasons.is_empty());
        assert!(reasons.contains(HideReason::Manual));
        assert!(reasons.contains(HideReason::TrayOnly));
        assert!(!reasons.contains(HideReason::Fullscreen));
        assert_eq!(
            reasons.reasons(),
            vec![HideReason::TrayOnly, HideReason::Manual]
        );

        reasons.remove(HideReason::Manual);
        reasons.remove(HideReason::TrayOnly);
        assert!(
            reasons.is_empty(),
            "removing all reasons must show the widget"
        );

        reasons.insert(HideReason::Fullscreen);
        reasons.insert(HideReason::DashboardOrRelaxOpen);
        reasons.remove(HideReason::Fullscreen);
        assert!(!reasons.is_empty());
        assert_eq!(reasons.reasons(), vec![HideReason::DashboardOrRelaxOpen]);
    }

    #[test]
    fn widget_without_saved_state_defaults_to_top_right_of_primary() {
        let rect = resolve_widget_rect_defaults(None, &two_monitors(), None);
        assert_eq!(rect.width, 380);
        assert_eq!(rect.height, 412);
        assert_eq!(rect.x, 1920 - 24 - 380);
        assert_eq!(rect.y, 24);
        assert_eq!(rect.monitor_name.as_deref(), Some("eDP-1"));
        assert_eq!(rect.scale_factor, 1.0);
    }

    #[test]
    fn widget_is_restored_on_its_saved_monitor() {
        let monitors = two_monitors();
        let saved = SavedWindowState {
            x: 2100,
            y: 200,
            width: 560,
            height: 92,
            monitor_name: Some("HDMI-1".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect_defaults(Some(&saved), &monitors, None);
        assert_eq!((rect.x, rect.y), (2100, 200));
        assert_eq!(rect.width, 560);
        assert_eq!(rect.monitor_name.as_deref(), Some("HDMI-1"));
    }

    #[test]
    fn missing_monitor_moves_widget_to_primary_with_same_logical_width() {
        let monitors = vec![monitor("eDP-1", 0, 0, 1920, 1080, 1.0, true)];
        let saved = SavedWindowState {
            x: 3000,
            y: 300,
            width: 370,
            height: 92,
            monitor_name: Some("DP-9".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect_defaults(Some(&saved), &monitors, None);
        assert_eq!(rect.width, 370);
        assert_eq!(rect.monitor_name.as_deref(), Some("eDP-1"));
        assert_eq!(rect.x, 1920 - 24 - 370);
        assert_eq!(rect.y, 24);
        assert!(rect.x >= 0 && rect.x + rect.width as i32 <= 1920);
    }

    #[test]
    fn off_screen_widget_is_clamped_onto_its_monitor() {
        let monitors = two_monitors();
        let saved = SavedWindowState {
            x: 5000,
            y: 4000,
            width: 380,
            height: 276,
            monitor_name: Some("HDMI-1".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect_defaults(Some(&saved), &monitors, None);
        assert_eq!(rect.x, 1920 + 2560 - 24 - 380);
        assert_eq!(rect.y, 1440 - 24 - 412);
    }

    #[test]
    fn negative_origin_monitor_left_of_primary_is_supported() {
        let monitors = vec![
            monitor("eDP-1", 0, 0, 1920, 1080, 1.0, true),
            monitor("DP-2", -1920, -200, 1920, 1080, 1.0, false),
        ];
        let saved = SavedWindowState {
            x: -1800,
            y: -100,
            width: 475,
            height: 92,
            monitor_name: Some("DP-2".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect_defaults(Some(&saved), &monitors, None);
        assert_eq!(rect.x, -1800);
        assert_eq!(rect.y, -100);
        assert_eq!(rect.monitor_name.as_deref(), Some("DP-2"));
    }

    #[test]
    fn widget_resizes_logically_and_scales_for_150_percent_dpi() {
        let monitors = vec![monitor("eDP-1", 0, 0, 2880, 1620, 1.5, true)];
        let rect = resolve_widget_rect_defaults(None, &monitors, Some(600.0));
        assert_eq!(rect.width, 900);
        assert_eq!(rect.height, 618);
        assert_eq!(rect.scale_factor, 1.5);
        assert!(rect.x >= 0 && rect.x + rect.width as i32 <= 2880);
        assert!(rect.y >= 0 && rect.y + rect.height as i32 <= 1620);

        // Moving from a 1.0 monitor to a 1.5 monitor rescales the saved
        // logical width rather than shrinking the widget.
        let mixed = vec![
            monitor("eDP-1", 0, 0, 2880, 1620, 1.5, true),
            monitor("HDMI-1", 2880, 0, 1920, 1080, 1.0, false),
        ];
        let saved = SavedWindowState {
            x: 3000,
            y: 50,
            width: 380,
            height: 276,
            monitor_name: Some("HDMI-1".to_owned()),
            scale_factor: 1.0,
        };
        let moved = resolve_widget_rect_defaults(Some(&saved), &mixed, None);
        assert_eq!(moved.width, 380);
        let saved_hi = SavedWindowState {
            x: 100,
            y: 100,
            width: 570,
            height: 618,
            monitor_name: Some("eDP-1".to_owned()),
            scale_factor: 1.5,
        };
        let restored = resolve_widget_rect_defaults(Some(&saved_hi), &mixed, None);
        assert_eq!(restored.width, 570);
        assert_eq!(restored.height, 618);
        assert_eq!(f64::from(restored.width) / restored.scale_factor, 380.0);
    }

    #[test]
    fn widget_width_is_clamped_even_if_callers_pass_extremes() {
        let monitors = two_monitors();
        let narrow = resolve_widget_rect_defaults(None, &monitors, Some(10.0));
        assert_eq!(narrow.width, 320);
        let wide = resolve_widget_rect_defaults(None, &monitors, Some(5000.0));
        assert_eq!(wide.width, 640);
    }

    #[test]
    fn widget_is_clamped_when_monitor_is_smaller_than_requested_width() {
        let monitors = vec![monitor("small", 0, 0, 300, 100, 1.0, true)];
        let rect = resolve_widget_rect_defaults(None, &monitors, Some(640.0));
        assert!(rect.width <= 300);
        assert!(rect.x >= 0);
        assert!(rect.y >= 0);
    }

    #[test]
    fn empty_monitor_list_falls_back_without_panicking() {
        let saved = SavedWindowState {
            x: 100,
            y: 100,
            width: 570,
            height: 618,
            monitor_name: Some("x".to_owned()),
            scale_factor: 1.5,
        };
        let rect = resolve_widget_rect_defaults(Some(&saved), &[], None);
        assert_eq!(rect.width, 570);
        assert_eq!(rect.height, 618);
        assert_eq!((rect.x, rect.y), (24, 24));
    }

    #[test]
    fn saved_state_without_monitor_name_uses_containing_monitor_or_primary() {
        let monitors = two_monitors();
        let on_second = SavedWindowState {
            x: 2000,
            y: 100,
            width: 475,
            height: 92,
            monitor_name: None,
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect_defaults(Some(&on_second), &monitors, None);
        assert_eq!(rect.monitor_name.as_deref(), Some("HDMI-1"));
        assert_eq!((rect.x, rect.y), (2000, 100));

        let orphan = SavedWindowState {
            x: 9000,
            y: 100,
            width: 475,
            height: 92,
            monitor_name: None,
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect_defaults(Some(&orphan), &monitors, None);
        assert_eq!(rect.monitor_name.as_deref(), Some("eDP-1"));
        assert_eq!(rect.x, 1920 - 24 - 475);
    }

    #[test]
    fn dashboard_restores_size_and_clamps_to_monitor() {
        let monitors = two_monitors();
        let saved = SavedWindowState {
            x: 2000,
            y: 100,
            width: 1080,
            height: 740,
            monitor_name: Some("HDMI-1".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_main_rect(
            Some(&saved),
            &monitors,
            1080.0,
            740.0,
            760.0,
            520.0,
            24,
            true,
        );
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (2000, 100, 1080, 740)
        );

        let huge = SavedWindowState {
            x: 9000,
            y: -900,
            width: 9000,
            height: 9000,
            monitor_name: Some("HDMI-1".to_owned()),
            scale_factor: 1.0,
        };
        let clamped = resolve_main_rect(
            Some(&huge),
            &monitors,
            1080.0,
            740.0,
            760.0,
            520.0,
            24,
            true,
        );
        assert_eq!(clamped.width, 2560 - 48);
        assert_eq!(clamped.height, 1440 - 48);
        assert_eq!(clamped.x, 1920 + 24);
        assert_eq!(clamped.y, 24);
    }

    #[test]
    fn dashboard_missing_monitor_centers_on_primary() {
        let monitors = vec![monitor("eDP-1", 0, 0, 1920, 1080, 1.0, true)];
        let saved = SavedWindowState {
            x: 3000,
            y: 100,
            width: 1080,
            height: 740,
            monitor_name: Some("DP-9".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_main_rect(
            Some(&saved),
            &monitors,
            1080.0,
            740.0,
            760.0,
            520.0,
            24,
            true,
        );
        assert_eq!(rect.width, 1080);
        assert_eq!(rect.height, 740);
        assert_eq!(rect.x, (1920 - 1080) / 2);
        assert_eq!(rect.y, (1080 - 740) / 2);
        assert_eq!(rect.monitor_name.as_deref(), Some("eDP-1"));
    }

    #[test]
    fn dashboard_minimum_size_is_respected_and_bounded_by_small_monitors() {
        let monitors = vec![monitor("small", 0, 0, 1024, 600, 1.0, true)];
        let saved = SavedWindowState {
            x: 10,
            y: 10,
            width: 300,
            height: 200,
            monitor_name: Some("small".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_main_rect(
            Some(&saved),
            &monitors,
            1080.0,
            740.0,
            760.0,
            520.0,
            24,
            true,
        );
        assert_eq!(rect.width, 760);
        assert_eq!(rect.height, 520);
        assert!(rect.x >= 24 && rect.y >= 24);

        let tiny = vec![monitor("tiny", 0, 0, 640, 400, 1.0, true)];
        let rect = resolve_main_rect(Some(&saved), &tiny, 1080.0, 740.0, 760.0, 520.0, 24, true);
        assert_eq!(rect.width, 640 - 48);
        assert_eq!(rect.height, 400 - 48);
    }

    #[test]
    fn widget_saved_at_origin_is_clamped_into_work_area_below_top_bar() {
        // Work area excludes a 40 px top bar (0, 40, 1366x728).
        let monitors = vec![MonitorInfo {
            name: Some("eDP-1".to_owned()),
            x: 0,
            y: 40,
            width: 1366,
            height: 728,
            scale_factor: 1.0,
            is_primary: true,
        }];
        let saved = SavedWindowState {
            x: 0,
            y: 0,
            width: 370,
            height: 92,
            monitor_name: Some("eDP-1".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect_defaults(Some(&saved), &monitors, None);
        assert_eq!(rect.x, 24);
        assert_eq!(rect.y, 64);
        assert_eq!(rect.width, 370);
        assert!(rect.y >= 40 + 24);
    }

    #[test]
    fn widget_without_positioning_ignores_saved_origin_but_keeps_width() {
        let monitors = vec![MonitorInfo {
            name: Some("eDP-1".to_owned()),
            x: 0,
            y: 40,
            width: 1600,
            height: 860,
            scale_factor: 1.0,
            is_primary: true,
        }];
        let saved = SavedWindowState {
            x: 0,
            y: 0,
            width: 560,
            height: 92,
            monitor_name: Some("eDP-1".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_widget_rect(
            Some(&saved),
            &monitors,
            None,
            WIDGET_WIDTH_MIN,
            WIDGET_WIDTH_MAX,
            WIDGET_HEIGHT_LOGICAL,
            24,
            false,
        );
        assert_eq!(rect.width, 560);
        assert_eq!(rect.x, 1600 - 24 - 560);
        assert_eq!(rect.y, 40 + 24);
    }

    #[test]
    fn dashboard_without_positioning_centers_in_work_area() {
        let monitors = vec![MonitorInfo {
            name: Some("eDP-1".to_owned()),
            x: 0,
            y: 40,
            width: 1366,
            height: 728,
            scale_factor: 1.0,
            is_primary: true,
        }];
        let saved = SavedWindowState {
            x: 0,
            y: 0,
            width: 1000,
            height: 700,
            monitor_name: Some("eDP-1".to_owned()),
            scale_factor: 1.0,
        };
        let rect = resolve_main_rect(
            Some(&saved),
            &monitors,
            1080.0,
            740.0,
            760.0,
            520.0,
            24,
            false,
        );
        assert_eq!(rect.width, 1000);
        // Height is clamped to the 728 px work area minus 2×24 px margin.
        assert_eq!(rect.height, 680);
        assert_eq!(rect.x, (1366 - 1000) / 2);
        assert_eq!(rect.y, 40 + (728 - 680) / 2);
    }
}
