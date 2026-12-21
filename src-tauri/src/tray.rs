//! System tray with live satirical telemetry (`10% · 48°C · Santuy`),
//! dynamic mascot status icons, cross-platform click behavior, and bilingual
//! menu controls.

use std::sync::Mutex;

use blay_core::model::sensor::SensorValue;
use blay_core::model::settings::{DisplayMode, Language, SettingUpdate};
use blay_core::model::telemetry::{BatteryState, TelemetrySnapshot};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
#[cfg(not(target_os = "linux"))]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, Wry};

use crate::ipc::error::AppError;
use crate::lifecycle::Lifecycle;
use crate::settings_service;
use crate::window_manager::WindowManager;

pub const TRAY_ID: &str = "blay-tray";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayTone {
    Normal = 0,
    Warn = 1,
    Danger = 2,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayTelemetrySummary {
    pub bar_label: String,
    pub status_line: String,
    pub tone: TrayTone,
}

struct TrayCopy {
    show_dashboard: &'static str,
    show_widget: &'static str,
    hide_widget: &'static str,
    relax: &'static str,
    tracking: &'static str,
    display_mode: &'static str,
    floating: &'static str,
    tray_only: &'static str,
    auto_hide: &'static str,
    settings: &'static str,
    quit: &'static str,
    initial_bar: &'static str,
    initial_status: &'static str,
}

fn tray_copy(language: Language) -> TrayCopy {
    match language {
        Language::Id => TrayCopy {
            show_dashboard: "Buka Dashboard",
            show_widget: "Tampilkan Widget",
            hide_widget: "Sembunyikan ke Bar",
            relax: "Mode Santai (Relax)",
            tracking: "Catat waktu layar",
            display_mode: "Mode Tampil",
            floating: "Mengambang",
            tray_only: "Bar / Tray Saja",
            auto_hide: "Auto-Sembunyi",
            settings: "Pengaturan…",
            quit: "Keluar blay.me",
            initial_bar: "blay.me · Absen",
            initial_status: "Absen dulu — baru bangun, cek sensor laptop…",
        },
        Language::En => TrayCopy {
            show_dashboard: "Show Dashboard",
            show_widget: "Show Widget",
            hide_widget: "Minimize to Bar",
            relax: "Relax Mode",
            tracking: "Track screen time",
            display_mode: "Display Mode",
            floating: "Floating",
            tray_only: "Bar / Tray Only",
            auto_hide: "Auto-Hide",
            settings: "Settings…",
            quit: "Quit blay.me",
            initial_bar: "blay.me · Waking",
            initial_status: "Clocking in — checking local laptop sensors…",
        },
    }
}

fn format_tray_screen_time(language: Language, active_seconds: u64) -> String {
    let minutes = active_seconds / 60;
    let hours = minutes / 60;
    let remainder = minutes % 60;
    match language {
        Language::Id => format!("Layar hari ini: {hours}j {remainder:02}m"),
        Language::En => format!("Screen time today: {hours}h {remainder:02}m"),
    }
}

/// Formats compact system-bar telemetry (`10% · 48°C · Santuy`) and full
/// corporate-sarcastic status copy from a real snapshot without guessing
/// unavailable sensors.
pub fn format_tray_telemetry(
    snapshot: &TelemetrySnapshot,
    language: Language,
) -> TrayTelemetrySummary {
    let cpu = snapshot
        .cpu
        .as_ref()
        .and_then(|reading| match reading.usage_pct {
            SensorValue::Available(v) if v.is_finite() => Some(v.clamp(0.0, 100.0)),
            _ => None,
        });
    let temp = snapshot
        .thermal
        .as_ref()
        .and_then(|reading| match reading.hottest_c {
            SensorValue::Available(v) if v.is_finite() => Some(v),
            _ => None,
        });
    let ram_pct = snapshot.memory.as_ref().and_then(|reading| {
        match (&reading.used_bytes, &reading.total_bytes) {
            (SensorValue::Available(used), SensorValue::Available(total)) if *total > 0 => {
                Some((*used as f64 / *total as f64 * 100.0).clamp(0.0, 100.0))
            }
            _ => None,
        }
    });
    let battery_pct = snapshot
        .battery
        .as_ref()
        .and_then(|reading| match reading.percent {
            SensorValue::Available(v) if v.is_finite() => Some(v.clamp(0.0, 100.0)),
            _ => None,
        });
    let is_charging = snapshot.battery.as_ref().is_some_and(|reading| {
        matches!(
            reading.state,
            SensorValue::Available(BatteryState::Charging | BatteryState::Full)
        )
    });

    if cpu.is_none() && temp.is_none() && ram_pct.is_none() {
        let copy = tray_copy(language);
        return TrayTelemetrySummary {
            bar_label: copy.initial_bar.to_owned(),
            status_line: copy.initial_status.to_owned(),
            tone: TrayTone::Normal,
        };
    }

    enum Mood {
        BatteryLow,
        Hot,
        CpuHigh,
        RamHigh,
        Warm,
        Chill,
    }

    let mood = if !is_charging && battery_pct.is_some_and(|b| b <= 15.0) {
        Mood::BatteryLow
    } else if temp.is_some_and(|t| t >= 82.0) {
        Mood::Hot
    } else if cpu.is_some_and(|c| c >= 85.0) {
        Mood::CpuHigh
    } else if ram_pct.is_some_and(|r| r >= 90.0) {
        Mood::RamHigh
    } else if cpu.is_some_and(|c| c >= 60.0)
        || temp.is_some_and(|t| t >= 72.0)
        || ram_pct.is_some_and(|r| r >= 80.0)
    {
        Mood::Warm
    } else {
        Mood::Chill
    };

    let (short_tag, long_title, quip, tone) = match (language, mood) {
        (Language::Id, Mood::BatteryLow) => (
            "Resign",
            "Mau resign",
            "colok charger sebelum kerjaan raib",
            TrayTone::Danger,
        ),
        (Language::Id, Mood::Hot) => (
            "Kompor",
            "Berasa kompor",
            "kipas lembur, kasih udara dikit",
            TrayTone::Danger,
        ),
        (Language::Id, Mood::CpuHigh) => (
            "Kerja rodi",
            "Kerja rodi",
            "CPU ngebut lembur bagai kuda",
            TrayTone::Danger,
        ),
        (Language::Id, Mood::RamHigh) => (
            "Sesak",
            "Sesak napas",
            "ikhlaskan tab minggu lalu",
            TrayTone::Danger,
        ),
        (Language::Id, Mood::Warm) => (
            "Lembur",
            "Mulai lembur",
            "agak ngos-ngosan tapi masih nurut",
            TrayTone::Warn,
        ),
        (Language::Id, Mood::Chill) => (
            "Santuy",
            "Santuy maksimal",
            "adem, siap maraton ngoding",
            TrayTone::Normal,
        ),
        (Language::En, Mood::BatteryLow) => (
            "Plug in!",
            "Drafting resignation",
            "plug in before work vanishes",
            TrayTone::Danger,
        ),
        (Language::En, Mood::Hot) => (
            "Toasty",
            "Stovetop mode",
            "fans on overtime, give the vents air",
            TrayTone::Danger,
        ),
        (Language::En, Mood::CpuHigh) => (
            "Sweating",
            "Working overtime",
            "CPU sprinting like a caffeinated intern",
            TrayTone::Danger,
        ),
        (Language::En, Mood::RamHigh) => (
            "Cramped",
            "Cramped RAM",
            "retire last Tuesday's tabs",
            TrayTone::Danger,
        ),
        (Language::En, Mood::Warm) => (
            "Overtime",
            "Starting overtime",
            "huffing a bit, still obeying",
            TrayTone::Warn,
        ),
        (Language::En, Mood::Chill) => (
            "Chill",
            "Peak chill",
            "cool and ready for a coding marathon",
            TrayTone::Normal,
        ),
    };

    let mut bar_parts = Vec::with_capacity(3);
    if let Some(c) = cpu {
        bar_parts.push(format!("{}%", c.round() as u32));
    }
    if let Some(t) = temp {
        bar_parts.push(format!("{}°C", t.round() as i32));
    }
    bar_parts.push(short_tag.to_owned());
    let bar_label = bar_parts.join(" · ");

    let mut detail_parts = Vec::with_capacity(4);
    if let Some(c) = cpu {
        detail_parts.push(format!("CPU {}%", c.round() as u32));
    }
    if let Some(t) = temp {
        detail_parts.push(format!("{}°C", t.round() as i32));
    }
    if let Some(r) = ram_pct {
        detail_parts.push(format!("RAM {}%", r.round() as u32));
    }
    if let Some(b) = battery_pct {
        if b <= 20.0 && !is_charging {
            let bat_prefix = match language {
                Language::Id => "Bat",
                Language::En => "Bat",
            };
            detail_parts.push(format!("{bat_prefix} {}%", b.round() as u32));
        }
    }
    let metrics_str = detail_parts.join(" · ");
    let status_line = if metrics_str.is_empty() {
        format!("{long_title} — {quip}")
    } else {
        format!("{long_title} · {metrics_str} — {quip}")
    };

    TrayTelemetrySummary {
        bar_label,
        status_line,
        tone,
    }
}

/// Overlays a crisp status dot in the bottom-right corner of the mascot tray
/// icon so Windows/macOS/Linux bars reflect system health at a glance.
fn build_tone_icons(base: Option<&Image<'_>>) -> Option<[Image<'static>; 3]> {
    let base = base?;
    let width = base.width();
    let height = base.height();
    if width < 8 || height < 8 {
        return None;
    }
    let raw = base.rgba();
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if raw.len() < expected {
        return None;
    }

    let make = |dot_rgb: [u8; 3]| -> Image<'static> {
        let mut buf = raw[..expected].to_vec();
        let radius = ((width.min(height) as f32) * 0.19).clamp(3.0, 9.0);
        let rim = radius + 1.5;
        let cx = width as f32 - rim - 0.5;
        let cy = height as f32 - rim - 0.5;
        let rim_sq = rim * rim;
        let rad_sq = radius * radius;

        for y in 0..height {
            let dy = y as f32 - cy;
            if dy.abs() > rim + 1.0 {
                continue;
            }
            for x in 0..width {
                let dx = x as f32 - cx;
                let d2 = dx * dx + dy * dy;
                if d2 <= rim_sq {
                    let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
                    if d2 <= rad_sq {
                        buf[idx] = dot_rgb[0];
                        buf[idx + 1] = dot_rgb[1];
                        buf[idx + 2] = dot_rgb[2];
                        buf[idx + 3] = 255;
                    } else {
                        // Crisp dark outline around the status dot.
                        buf[idx] = 20;
                        buf[idx + 1] = 24;
                        buf[idx + 2] = 34;
                        buf[idx + 3] = 255;
                    }
                }
            }
        }
        Image::new_owned(buf, width, height)
    };

    Some([
        make([16, 185, 129]),  // Normal: emerald
        make([245, 158, 11]),  // Warn: amber
        make([248, 113, 113]), // Danger: coral-red
    ])
}

struct TrayDynamicState {
    language: Language,
    last_active_seconds: u64,
    widget_visible: bool,
    last_bar_label: String,
    last_status_line: String,
    last_tone: Option<TrayTone>,
    last_snapshot: Option<TelemetrySnapshot>,
}

/// Check-menu items managed so tray checkmarks, live telemetry labels, and
/// toggle items stay in sync from any source (tray, dashboard, monitor, IPC).
pub struct TrayMenuState {
    app: AppHandle,
    status_summary: MenuItem<Wry>,
    toggle_widget: MenuItem<Wry>,
    show_dashboard: MenuItem<Wry>,
    relax: MenuItem<Wry>,
    display_mode_menu: Submenu<Wry>,
    settings: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    floating: CheckMenuItem<Wry>,
    tray_only: CheckMenuItem<Wry>,
    auto_hide: CheckMenuItem<Wry>,
    screen_time: MenuItem<Wry>,
    tracking: CheckMenuItem<Wry>,
    tone_icons: Option<[Image<'static>; 3]>,
    dynamic: Mutex<TrayDynamicState>,
}

impl TrayMenuState {
    pub fn set_mode(&self, mode: DisplayMode) {
        if let Err(error) = self.floating.set_checked(mode == DisplayMode::Floating) {
            tracing::debug!(error = %error, "tray floating check failed");
        }
        if let Err(error) = self.tray_only.set_checked(mode == DisplayMode::TrayOnly) {
            tracing::debug!(error = %error, "tray tray_only check failed");
        }
        if let Err(error) = self.auto_hide.set_checked(mode == DisplayMode::AutoHide) {
            tracing::debug!(error = %error, "tray auto_hide check failed");
        }
    }

    pub fn set_widget_visible(&self, visible: bool) {
        let label = {
            let mut guard = self
                .dynamic
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.widget_visible == visible {
                return;
            }
            guard.widget_visible = visible;
            let copy = tray_copy(guard.language);
            if visible {
                copy.hide_widget
            } else {
                copy.show_widget
            }
        };
        if let Err(error) = self.toggle_widget.set_text(label) {
            tracing::debug!(error = %error, "tray toggle_widget text failed");
        }
    }

    pub fn set_screen_time(&self, active_seconds: u64) {
        let lang = {
            let mut guard = self
                .dynamic
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.last_active_seconds = active_seconds;
            guard.language
        };
        let text = format_tray_screen_time(lang, active_seconds);
        if let Err(error) = self.screen_time.set_text(text) {
            tracing::debug!(error = %error, "tray screen_time text failed");
        }
    }

    pub fn set_tracking(&self, enabled: bool) {
        if let Err(error) = self.tracking.set_checked(enabled) {
            tracing::debug!(error = %error, "tray tracking check failed");
        }
    }

    pub fn set_language(&self, language: Language) {
        let (active_seconds, widget_visible, snapshot) = {
            let mut guard = self
                .dynamic
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.language = language;
            (
                guard.last_active_seconds,
                guard.widget_visible,
                guard.last_snapshot.clone(),
            )
        };
        let copy = tray_copy(language);
        let _ = self.show_dashboard.set_text(copy.show_dashboard);
        let _ = self.toggle_widget.set_text(if widget_visible {
            copy.hide_widget
        } else {
            copy.show_widget
        });
        let _ = self.relax.set_text(copy.relax);
        let _ = self
            .screen_time
            .set_text(format_tray_screen_time(language, active_seconds));
        let _ = self.tracking.set_text(copy.tracking);
        let _ = self.display_mode_menu.set_text(copy.display_mode);
        let _ = self.floating.set_text(copy.floating);
        let _ = self.tray_only.set_text(copy.tray_only);
        let _ = self.auto_hide.set_text(copy.auto_hide);
        let _ = self.settings.set_text(copy.settings);
        let _ = self.quit.set_text(copy.quit);

        if let Some(snapshot) = snapshot {
            self.update_telemetry(&snapshot);
        } else {
            let _ = self.status_summary.set_text(copy.initial_status);
            if let Some(tray) = self.app.tray_by_id(TRAY_ID) {
                let _ = tray.set_title(Some(copy.initial_bar));
                let _ = tray.set_tooltip(Some(copy.initial_status));
            }
        }
    }

    /// Refreshes the native top-bar label (`10% · 48°C · Santuy`), menu
    /// satirical status row, hover tooltip, and dynamic status-dot mascot icon.
    /// Calls are deduplicated so OS panels never flicker or churn temp files.
    pub fn update_telemetry(&self, snapshot: &TelemetrySnapshot) {
        let (summary, bar_changed, status_changed, tone_changed) = {
            let mut guard = self
                .dynamic
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let summary = format_tray_telemetry(snapshot, guard.language);
            let bar_changed = guard.last_bar_label != summary.bar_label;
            let status_changed = guard.last_status_line != summary.status_line;
            let tone_changed = guard.last_tone != Some(summary.tone);
            if bar_changed {
                guard.last_bar_label.clone_from(&summary.bar_label);
            }
            if status_changed {
                guard.last_status_line.clone_from(&summary.status_line);
            }
            if tone_changed {
                guard.last_tone = Some(summary.tone);
            }
            guard.last_snapshot = Some(snapshot.clone());
            (summary, bar_changed, status_changed, tone_changed)
        };

        if status_changed {
            if let Err(error) = self.status_summary.set_text(&summary.status_line) {
                tracing::debug!(error = %error, "tray status_summary text failed");
            }
        }

        if let Some(tray) = self.app.tray_by_id(TRAY_ID) {
            if bar_changed {
                if let Err(error) = tray.set_title(Some(&summary.bar_label)) {
                    tracing::debug!(error = %error, "tray set_title failed");
                }
            }
            if status_changed {
                if let Err(error) = tray.set_tooltip(Some(&summary.status_line)) {
                    tracing::debug!(error = %error, "tray set_tooltip failed");
                }
            }
            if tone_changed {
                if let Some(icons) = &self.tone_icons {
                    let icon = icons[summary.tone as usize].clone();
                    if let Err(error) = tray.set_icon(Some(icon)) {
                        tracing::debug!(error = %error, "tray set_icon failed");
                    }
                }
            }
        }
    }
}

fn tray_error(context: &str, error: impl std::fmt::Display) -> AppError {
    tracing::error!(context, error = %error, "tray operation failed");
    AppError::internal("The system tray could not be created.")
}

/// Creates and configures the system tray / top-bar icon and menu.
pub fn create_tray(
    app: &AppHandle,
    window_manager: WindowManager,
    initial_mode: DisplayMode,
    initial_tracking: bool,
    initial_language: Language,
) -> Result<TrayIcon<Wry>, AppError> {
    let copy = tray_copy(initial_language);
    let status_summary = MenuItem::with_id(
        app,
        "status_summary",
        copy.initial_status,
        false,
        None::<&str>,
    )
    .map_err(|error| tray_error("build status_summary item", error))?;
    let separator0 =
        PredefinedMenuItem::separator(app).map_err(|error| tray_error("build separator", error))?;

    let initial_widget_visible = initial_mode != DisplayMode::TrayOnly;
    let toggle_widget = MenuItem::with_id(
        app,
        "toggle_widget",
        if initial_widget_visible {
            copy.hide_widget
        } else {
            copy.show_widget
        },
        true,
        None::<&str>,
    )
    .map_err(|error| tray_error("build toggle_widget item", error))?;
    let show_dashboard = MenuItem::with_id(
        app,
        "show_dashboard",
        copy.show_dashboard,
        true,
        None::<&str>,
    )
    .map_err(|error| tray_error("build show_dashboard item", error))?;
    let relax_item = MenuItem::with_id(app, "show_relax", copy.relax, true, None::<&str>)
        .map_err(|error| tray_error("build show_relax item", error))?;
    let screen_time = MenuItem::with_id(
        app,
        "screen_time",
        format_tray_screen_time(initial_language, 0),
        false,
        None::<&str>,
    )
    .map_err(|error| tray_error("build screen_time item", error))?;
    let tracking = CheckMenuItem::with_id(
        app,
        "tracking_enabled",
        copy.tracking,
        true,
        initial_tracking,
        None::<&str>,
    )
    .map_err(|error| tray_error("build tracking item", error))?;
    let separator1 =
        PredefinedMenuItem::separator(app).map_err(|error| tray_error("build separator", error))?;

    let floating = CheckMenuItem::with_id(
        app,
        "display_mode_floating",
        copy.floating,
        true,
        initial_mode == DisplayMode::Floating,
        None::<&str>,
    )
    .map_err(|error| tray_error("build floating item", error))?;
    let tray_only = CheckMenuItem::with_id(
        app,
        "display_mode_tray_only",
        copy.tray_only,
        true,
        initial_mode == DisplayMode::TrayOnly,
        None::<&str>,
    )
    .map_err(|error| tray_error("build tray_only item", error))?;
    let auto_hide = CheckMenuItem::with_id(
        app,
        "display_mode_auto_hide",
        copy.auto_hide,
        true,
        initial_mode == DisplayMode::AutoHide,
        None::<&str>,
    )
    .map_err(|error| tray_error("build auto_hide item", error))?;
    let display_mode_menu = Submenu::with_items(
        app,
        copy.display_mode,
        true,
        &[&floating, &tray_only, &auto_hide],
    )
    .map_err(|error| tray_error("build display mode submenu", error))?;

    let separator2 =
        PredefinedMenuItem::separator(app).map_err(|error| tray_error("build separator", error))?;
    let settings_item = MenuItem::with_id(app, "open_settings", copy.settings, true, None::<&str>)
        .map_err(|error| tray_error("build settings item", error))?;
    let separator3 =
        PredefinedMenuItem::separator(app).map_err(|error| tray_error("build separator", error))?;
    let quit_item = MenuItem::with_id(app, "quit", copy.quit, true, None::<&str>)
        .map_err(|error| tray_error("build quit item", error))?;

    let menu = Menu::with_items(
        app,
        &[
            &status_summary,
            &separator0,
            &toggle_widget,
            &show_dashboard,
            &relax_item,
            &screen_time,
            &tracking,
            &separator1,
            &display_mode_menu,
            &separator2,
            &settings_item,
            &separator3,
            &quit_item,
        ],
    )
    .map_err(|error| tray_error("build tray menu", error))?;

    let tone_icons = build_tone_icons(app.default_window_icon());

    app.manage(TrayMenuState {
        app: app.clone(),
        status_summary,
        toggle_widget,
        show_dashboard,
        relax: relax_item,
        display_mode_menu,
        settings: settings_item,
        quit: quit_item,
        floating,
        tray_only,
        auto_hide,
        screen_time,
        tracking,
        tone_icons: tone_icons.clone(),
        dynamic: Mutex::new(TrayDynamicState {
            language: initial_language,
            last_active_seconds: 0,
            widget_visible: initial_widget_visible,
            last_bar_label: copy.initial_bar.to_owned(),
            last_status_line: copy.initial_status.to_owned(),
            last_tone: Some(TrayTone::Normal),
            last_snapshot: None,
        }),
    });
    let menu_state = app.state::<TrayMenuState>();
    menu_state.set_mode(initial_mode);
    let window_manager_for_menu = window_manager.clone();

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .title(copy.initial_bar)
        .tooltip(copy.initial_status)
        .on_menu_event(move |app, event| {
            let id = event.id.as_ref();
            match id {
                "toggle_widget" => {
                    let manager = app.state::<WindowManager>();
                    let vis = manager.visibility_map();
                    let currently_shown = vis
                        .get(&crate::window_manager::WindowLabel::Widget)
                        .copied()
                        .unwrap_or(false)
                        && !manager.widget_collapsed();
                    if currently_shown {
                        if let Err(error) = manager.hide_widget() {
                            tracing::warn!(error = %error, "tray hide widget failed");
                        }
                    } else {
                        let state = app.state::<crate::app_state::AppState>();
                        if state.settings().display_mode == DisplayMode::TrayOnly {
                            if let Err(error) = settings_service::apply_setting_update(
                                app,
                                SettingUpdate::DisplayMode(DisplayMode::Floating),
                            ) {
                                tracing::warn!(error = %error, "tray show widget mode change failed");
                            }
                        }
                        if let Err(error) = manager.show_widget() {
                            tracing::warn!(error = %error, "tray show widget failed");
                        }
                    }
                }
                "show_dashboard" => {
                    let manager = app.state::<WindowManager>();
                    if let Err(error) = manager.open_dashboard(true) {
                        tracing::warn!(error = %error, "tray show dashboard failed");
                    }
                }
                "show_relax" => {
                    let manager = app.state::<WindowManager>();
                    if let Err(error) = manager.open_relax() {
                        tracing::warn!(error = %error, "tray show relax failed");
                    }
                }
                "open_settings" => {
                    if let Err(error) =
                        window_manager_for_menu.open_dashboard_at(true, Some("settings"))
                    {
                        tracing::warn!(error = %error, "tray open settings failed");
                    }
                }
                "tracking_enabled" => {
                    let state = app.state::<crate::app_state::AppState>();
                    let current = state.settings().wellbeing.tracking_enabled;
                    if let Err(error) = settings_service::apply_setting_update(
                        app,
                        SettingUpdate::TrackingEnabled(!current),
                    ) {
                        tracing::warn!(error = %error, "tray tracking toggle failed");
                        if let Some(menu_state) = app.try_state::<TrayMenuState>() {
                            menu_state.set_tracking(current);
                        }
                    }
                }
                "quit" => {
                    app.state::<Lifecycle>().request_quit(app);
                }
                other if other.starts_with("display_mode_") => {
                    let mode = match other {
                        "display_mode_floating" => DisplayMode::Floating,
                        "display_mode_tray_only" => DisplayMode::TrayOnly,
                        "display_mode_auto_hide" => DisplayMode::AutoHide,
                        _ => return,
                    };
                    if let Err(error) = settings_service::apply_setting_update(
                        app,
                        SettingUpdate::DisplayMode(mode),
                    ) {
                        tracing::warn!(error = %error, "tray display mode change failed");
                        if let Some(menu_state) = app.try_state::<TrayMenuState>() {
                            menu_state.set_mode(
                                app.state::<crate::app_state::AppState>()
                                    .settings()
                                    .display_mode,
                            );
                        }
                    }
                }
                _ => {}
            }
        });

    // On Windows and macOS, left-clicking the tray / Menu Bar item toggles the
    // widget directly without opening a submenu; right-click opens the menu.
    #[cfg(not(target_os = "linux"))]
    {
        builder = builder
            .show_menu_on_left_click(false)
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    let app = tray.app_handle();
                    let manager = app.state::<WindowManager>();
                    let state = app.state::<crate::app_state::AppState>();
                    if state.settings().display_mode == DisplayMode::TrayOnly {
                        let _ = settings_service::apply_setting_update(
                            app,
                            SettingUpdate::DisplayMode(DisplayMode::Floating),
                        );
                    }
                    if let Err(error) = manager.toggle_widget() {
                        tracing::warn!(error = %error, "tray left-click toggle failed");
                    }
                }
            });
    }

    if let Some(icons) = tone_icons {
        builder = builder.icon(icons[TrayTone::Normal as usize].clone());
    } else if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder
        .build(app)
        .map_err(|error| tray_error("build tray icon", error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use blay_core::model::sensor::UnavailabilityReason;
    use blay_core::model::telemetry::{BatteryReading, CpuReading, MemoryReading, ThermalReading};

    fn cpu_reading(pct: f64) -> CpuReading {
        CpuReading {
            usage_pct: SensorValue::Available(pct),
            frequency_mhz: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
        }
    }

    fn thermal_reading(c: SensorValue<f64>) -> ThermalReading {
        ThermalReading {
            hottest_c: c,
            hottest_label: None,
            fan_rpm: SensorValue::Unavailable(UnavailabilityReason::NoHardware),
            sensor_count: 1,
        }
    }

    #[test]
    fn tray_telemetry_formats_cpu_temp_and_satirical_copy_in_id_and_en() {
        let mut snap = TelemetrySnapshot::empty();
        snap.cpu = Some(cpu_reading(10.2));
        snap.thermal = Some(thermal_reading(SensorValue::Available(48.4)));
        snap.memory = Some(MemoryReading {
            used_bytes: SensorValue::Available(5 * 1024 * 1024 * 1024),
            total_bytes: SensorValue::Available(16 * 1024 * 1024 * 1024),
            swap_used_bytes: SensorValue::Available(0),
            swap_total_bytes: SensorValue::Available(0),
        });

        let id = format_tray_telemetry(&snap, Language::Id);
        assert_eq!(id.bar_label, "10% · 48°C · Santuy");
        assert!(id.status_line.contains("Santuy maksimal"));
        assert!(id.status_line.contains("48°C"));
        assert_eq!(id.tone, TrayTone::Normal);

        let en = format_tray_telemetry(&snap, Language::En);
        assert_eq!(en.bar_label, "10% · 48°C · Chill");
        assert!(en.status_line.contains("Peak chill"));
        assert_eq!(en.tone, TrayTone::Normal);
    }

    #[test]
    fn tray_telemetry_escalates_satirical_tone_for_heat_and_high_cpu() {
        let mut hot = TelemetrySnapshot::empty();
        hot.cpu = Some(cpu_reading(42.0));
        hot.thermal = Some(thermal_reading(SensorValue::Available(86.0)));
        let summary = format_tray_telemetry(&hot, Language::Id);
        assert_eq!(summary.bar_label, "42% · 86°C · Kompor");
        assert!(summary.status_line.contains("Berasa kompor"));
        assert_eq!(summary.tone, TrayTone::Danger);

        let mut no_temp = TelemetrySnapshot::empty();
        no_temp.cpu = Some(cpu_reading(91.0));
        no_temp.thermal = Some(thermal_reading(SensorValue::Unavailable(
            UnavailabilityReason::NoHardware,
        )));
        let summary = format_tray_telemetry(&no_temp, Language::Id);
        assert_eq!(summary.bar_label, "91% · Kerja rodi");
        assert!(!summary.bar_label.contains("°C"));
        assert_eq!(summary.tone, TrayTone::Danger);
    }

    #[test]
    fn tray_telemetry_flags_low_discharging_battery_without_faking_when_empty() {
        let empty = TelemetrySnapshot::empty();
        let initial = format_tray_telemetry(&empty, Language::Id);
        assert_eq!(initial.bar_label, "blay.me · Absen");
        assert_eq!(initial.tone, TrayTone::Normal);

        let mut low = TelemetrySnapshot::empty();
        low.cpu = Some(cpu_reading(18.0));
        low.thermal = Some(thermal_reading(SensorValue::Available(49.0)));
        low.battery = Some(BatteryReading {
            percent: SensorValue::Available(12.0),
            state: SensorValue::Available(BatteryState::Discharging),
            health_pct: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
            power_w: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
            cycle_count: SensorValue::Unavailable(UnavailabilityReason::NotSupported),
        });
        let summary = format_tray_telemetry(&low, Language::Id);
        assert_eq!(summary.bar_label, "18% · 49°C · Resign");
        assert!(summary.status_line.contains("Mau resign"));
        assert_eq!(summary.tone, TrayTone::Danger);
    }
}
