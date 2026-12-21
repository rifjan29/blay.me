//! Window lifecycle, display modes, geometry persistence, and widget controls.
//!
//! Every window operation is driven from Rust so the frontend never needs
//! Tauri window permissions (ADR-0006, ADR-0009). State mutations happen under
//! a single mutex; visibility is published through a watch channel that the
//! monitoring publisher subscribes to.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
use blay_core::model::settings::{
    AppSettings, DisplayMode, WIDGET_HEIGHT_LOGICAL, WIDGET_WIDTH_DEFAULT, WIDGET_WIDTH_MAX,
    WIDGET_WIDTH_MIN,
};
use blay_core::model::window::{
    resolve_main_rect, resolve_widget_rect, HiddenReasons, HideReason, MonitorInfo, PhysicalRect,
    SavedWindowState,
};
use blay_core::ports::ForegroundMonitor;
use blay_core::time::unix_now;
use blay_core::WindowKind;
use blay_storage::repo::window_state::{get_window_state, save_window_state};
use blay_storage::DbClient;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Position, Size,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use tauri_runtime::ResizeDirection;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use crate::ipc::dto::{hide_reason_str, WidgetGeometryDto};
use crate::ipc::error::AppError;

const GEOMETRY_SAVE_DEBOUNCE: Duration = Duration::from_millis(500);
const BACKGROUND_TICK: Duration = Duration::from_millis(250);
const FULLSCREEN_POLL_INTERVAL: Duration = Duration::from_millis(500);
const MONITOR_POLL_INTERVAL: Duration = Duration::from_secs(3);

/// Compact "pill" the widget collapses into when the user hides it. Keeping a
/// small clickable pill on screen means the widget can always be restored,
/// even on desktops without a system tray (e.g. GNOME without AppIndicator).
const WIDGET_PILL_WIDTH_LOGICAL: f64 = 176.0;
const WIDGET_PILL_HEIGHT_LOGICAL: f64 = 40.0;

/// Logical windows managed by the desktop shell. Tray is not a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowLabel {
    Main,
    Widget,
    Relax,
}

impl WindowLabel {
    pub const ALL: [Self; 3] = [Self::Main, Self::Widget, Self::Relax];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Widget => "widget",
            Self::Relax => "relax",
        }
    }

    pub fn from_kind(kind: WindowKind) -> Self {
        match kind {
            WindowKind::Main => Self::Main,
            WindowKind::Widget => Self::Widget,
            WindowKind::Relax => Self::Relax,
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "main" => Some(Self::Main),
            "widget" => Some(Self::Widget),
            "relax" => Some(Self::Relax),
            _ => None,
        }
    }
}

/// Full-window operations exposed to the IPC layer.
#[derive(Debug, Clone, PartialEq)]
pub enum WindowCommand {
    OpenDashboard,
    CloseDashboard,
    HideWidget,
    ShowWidget,
    OpenRelax,
    CloseRelax,
    Minimize,
    MinimizeToWidget,
    StartDragging,
    StartResizeRight,
}

/// Event emitted to visible windows when window/widget state changes.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowStateEvent {
    pub display_mode: DisplayMode,
    pub widget: WidgetGeometryDto,
    pub widget_hidden_reasons: Vec<&'static str>,
    pub widget_visible: bool,
    pub widget_collapsed: bool,
    pub main_visible: bool,
    pub relax_visible: bool,
}

struct WindowEntry {
    window: WebviewWindow,
    /// Effective visibility: requested shown and not minimized.
    visible: bool,
    /// User/display-mode requested visibility (before minimize detection).
    shown: bool,
    always_on_top: bool,
}

struct WindowManagerInner {
    app: AppHandle,
    settings: AppSettings,
    monitors: Vec<MonitorInfo>,
    windows: HashMap<WindowLabel, WindowEntry>,
    saved: HashMap<WindowLabel, SavedWindowState>,
    /// The widget is shown as the compact pill instead of the full card
    /// (used only when the desktop lacks a system tray / top-bar indicator).
    widget_collapsed: bool,
    /// The user minimized the widget to the native system tray / top bar so
    /// zero floating windows obstruct other desktop applications.
    widget_manually_hidden: bool,
    fullscreen_active: bool,
    foreground_monitor: Arc<dyn ForegroundMonitor>,
    foreground_permanently_unsupported: bool,
    foreground_unavailable: Option<&'static str>,
    transparency_supported: bool,
    /// False on Wayland/no display: the compositor owns window placement, so
    /// saved origins are ignored and never refreshed from `outer_position`.
    positioning_supported: bool,
    last_fullscreen_poll: Option<Instant>,
    last_monitor_poll: Option<Instant>,
    /// View requested for the next lazy dashboard creation (from the tray).
    pending_main_view: Option<String>,
}

/// Cloneable handle shared with tray callbacks, commands, and background tasks.
#[derive(Clone)]
pub struct WindowManager {
    inner: Arc<Mutex<WindowManagerInner>>,
    pending: Arc<Mutex<HashMap<WindowLabel, Instant>>>,
    maintenance_in_flight: Arc<AtomicBool>,
    visibility_tx: watch::Sender<HashMap<WindowLabel, bool>>,
    db_client: DbClient,
}

fn window_error(context: &str, error: impl std::fmt::Display) -> AppError {
    tracing::warn!(context, error = %error, "window operation failed");
    AppError::internal("The window operation could not be completed.")
}

fn apply_rect(window: &WebviewWindow, rect: &PhysicalRect) {
    if let Err(error) =
        window.set_position(Position::Physical(PhysicalPosition::new(rect.x, rect.y)))
    {
        tracing::debug!(error = %error, "set_position was not applied by the window manager");
    }
    if let Err(error) = window.set_size(Size::Physical(PhysicalSize::new(rect.width, rect.height)))
    {
        tracing::debug!(error = %error, "set_size was not applied by the window manager");
    }
}

impl WindowManager {
    /// Loads saved geometry and constructs the manager. No window is created
    /// until `initialize` or an explicit command asks for one.
    pub fn new(app: AppHandle, db_client: DbClient, settings: AppSettings) -> Self {
        let mut saved = HashMap::new();
        for label in [WindowLabel::Main, WindowLabel::Widget] {
            let key = label.as_str();
            match db_client.call(move |conn| get_window_state(conn, key)) {
                Ok(Some(state)) => {
                    saved.insert(label, state);
                }
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(error = %error, label = key, "saved window state unreadable")
                }
            }
        }

        let monitors = current_monitors(&app);
        let (visibility_tx, _) = watch::channel(HashMap::new());
        let manager = Self {
            inner: Arc::new(Mutex::new(WindowManagerInner {
                app,
                settings,
                monitors,
                windows: HashMap::new(),
                saved,
                widget_collapsed: false,
                widget_manually_hidden: false,
                fullscreen_active: false,
                foreground_monitor: blay_platform::foreground_monitor(),
                foreground_permanently_unsupported: false,
                foreground_unavailable: None,
                transparency_supported: blay_platform::transparency_supported(),
                positioning_supported: blay_platform::window_positioning_supported(),
                last_fullscreen_poll: None,
                last_monitor_poll: Some(Instant::now()),
                pending_main_view: None,
            })),
            pending: Arc::new(Mutex::new(HashMap::new())),
            maintenance_in_flight: Arc::new(AtomicBool::new(false)),
            visibility_tx,
            db_client,
        };
        {
            let inner = manager.lock();
            manager.publish_visibility(&inner);
        }
        manager
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, WindowManagerInner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn monitors(&self) -> Vec<MonitorInfo> {
        self.lock().monitors.clone()
    }

    /// Applies the startup display mode and starts background maintenance.
    /// When `open_dashboard_now` is true, the dashboard is opened immediately
    /// without creating a throwaway widget window first.
    pub fn initialize(
        &self,
        cancel: CancellationToken,
        open_dashboard_now: bool,
    ) -> Result<(), AppError> {
        if open_dashboard_now {
            if let Err(error) = self.open_dashboard(true) {
                tracing::warn!(error = %error, "could not open dashboard at startup");
                self.reconcile();
            }
        } else {
            self.reconcile();
        }
        self.start_background_tasks(cancel);
        Ok(())
    }

    /// Re-reads monitor layout and re-clamps windows that are currently open.
    pub fn refresh_monitors(&self) {
        let app = self.lock().app.clone();
        let monitors = current_monitors(&app);
        let mut inner = self.lock();
        if monitors_equal(&inner.monitors, &monitors) {
            return;
        }
        tracing::info!(
            from_count = inner.monitors.len(),
            to_count = monitors.len(),
            "monitor layout changed"
        );
        inner.monitors = monitors;
        self.reposition_windows_for_monitors(&mut inner);
    }

    /// Moves open windows back onto an attached monitor after a hotplug or
    /// resolution change. Saved states are updated so a restart stays
    /// consistent.
    fn reposition_windows_for_monitors(&self, inner: &mut WindowManagerInner) {
        let main_saved = inner.saved.get(&WindowLabel::Main).cloned();
        if inner.windows.contains_key(&WindowLabel::Main) {
            let rect = resolve_main_rect(
                main_saved.as_ref(),
                &inner.monitors,
                1080.0,
                740.0,
                760.0,
                520.0,
                24,
                inner.positioning_supported,
            );
            if let Some(entry) = inner.windows.get(&WindowLabel::Main) {
                apply_rect(&entry.window, &rect);
            }
            let state = saved_from_rect(&rect);
            inner.saved.insert(WindowLabel::Main, state.clone());
            self.persist_saved_state(WindowLabel::Main, state);
        }

        let widget_saved = inner.saved.get(&WindowLabel::Widget).cloned();
        if inner.windows.contains_key(&WindowLabel::Widget) {
            let collapsed = inner.widget_collapsed;
            let rect = Self::widget_rect(inner, collapsed);
            if let Some(entry) = inner.windows.get(&WindowLabel::Widget) {
                apply_rect(&entry.window, &rect);
            }
            let state = if collapsed {
                let scale = rect.scale_factor.max(0.25);
                let logical_width = widget_saved
                    .as_ref()
                    .map(|saved| f64::from(saved.width) / saved.scale_factor.max(0.25))
                    .unwrap_or(WIDGET_WIDTH_DEFAULT);
                SavedWindowState {
                    x: rect.x,
                    y: rect.y,
                    width: (logical_width * scale).round().max(1.0) as u32,
                    height: (WIDGET_HEIGHT_LOGICAL * scale).round().max(1.0) as u32,
                    monitor_name: rect.monitor_name.clone(),
                    scale_factor: scale,
                }
            } else {
                saved_from_rect(&rect)
            };
            inner.saved.insert(WindowLabel::Widget, state.clone());
            self.persist_saved_state(WindowLabel::Widget, state);
        }

        if inner.windows.contains_key(&WindowLabel::Relax) {
            if let Some(monitor) = inner
                .monitors
                .iter()
                .find(|monitor| monitor.is_primary)
                .or(inner.monitors.first())
            {
                let scale = monitor.scale_factor.max(0.25);
                let width = ((960.0 * scale).round() as u32).min(monitor.width);
                let height = ((640.0 * scale).round() as u32).min(monitor.height);
                let rect = PhysicalRect {
                    x: monitor.x + (monitor.width.saturating_sub(width) / 2) as i32,
                    y: monitor.y + (monitor.height.saturating_sub(height) / 2) as i32,
                    width,
                    height,
                    monitor_name: monitor.name.clone(),
                    scale_factor: scale,
                };
                if let Some(entry) = inner.windows.get(&WindowLabel::Relax) {
                    apply_rect(&entry.window, &rect);
                }
            }
        }
    }

    /// Applies changed settings to live windows (mode, always-on-top, opacity).
    pub fn apply_settings(&self, settings: &AppSettings) {
        let mut inner = self.lock();
        let previous_mode = inner.settings.display_mode;
        inner.settings = settings.clone();

        if let Some(entry) = inner.windows.get_mut(&WindowLabel::Widget) {
            let always_on_top_changed = entry.always_on_top != settings.widget_always_on_top;
            entry.always_on_top = settings.widget_always_on_top;
            if always_on_top_changed {
                if let Err(error) = entry
                    .window
                    .set_always_on_top(settings.widget_always_on_top)
                {
                    tracing::debug!(error = %error, "could not apply always-on-top");
                }
            }
        }

        if previous_mode != settings.display_mode {
            tracing::info!(
                from = %previous_mode,
                to = %settings.display_mode,
                "display mode changed"
            );
        }
        self.reconcile_locked(&mut inner);
        let app = inner.app.clone();
        let tray_widget_visible = inner
            .windows
            .get(&WindowLabel::Widget)
            .is_some_and(|entry| entry.visible)
            && !inner.widget_collapsed;
        drop(inner);
        if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
            tray.set_widget_visible(tray_widget_visible);
        }
    }

    /// Executes a validated window command.
    pub fn execute(&self, command: WindowCommand) -> Result<(), AppError> {
        match command {
            WindowCommand::OpenDashboard => self.open_dashboard(true),
            WindowCommand::CloseDashboard => self.close_dashboard(),
            WindowCommand::HideWidget => self.hide_widget(),
            WindowCommand::ShowWidget => self.show_widget(),
            WindowCommand::OpenRelax => self.open_relax(),
            WindowCommand::CloseRelax => self.close_relax(),
            WindowCommand::Minimize => self.minimize_main(),
            WindowCommand::MinimizeToWidget => self.minimize_to_widget(),
            WindowCommand::StartDragging => self.start_dragging(),
            WindowCommand::StartResizeRight => self.start_resize_right(),
        }
    }

    pub fn open_dashboard(&self, focus: bool) -> Result<(), AppError> {
        let mut inner = self.lock();
        if inner.windows.contains_key(&WindowLabel::Main) {
            if let Some(entry) = inner.windows.get_mut(&WindowLabel::Main) {
                if let Err(error) = entry.window.show() {
                    return Err(window_error("show dashboard", error));
                }
                if let Err(error) = entry.window.unminimize() {
                    tracing::debug!(error = %error, "could not unminimize dashboard");
                }
                if focus {
                    let _ = entry.window.set_focus();
                }
                entry.shown = true;
                entry.visible = true;
            }
        } else {
            self.create_window_locked(&mut inner, WindowLabel::Main)?;
            if let Some(entry) = inner.windows.get_mut(&WindowLabel::Main) {
                if let Err(error) = entry.window.show() {
                    return Err(window_error("show dashboard", error));
                }
                if focus {
                    let _ = entry.window.set_focus();
                }
                entry.shown = true;
                entry.visible = true;
            }
        }
        self.reconcile_locked(&mut inner);
        Ok(())
    }

    /// Opens the dashboard. When it is created lazily, `view` becomes an
    /// initial query parameter; when it already exists, `navigate` is emitted.
    pub fn open_dashboard_at(&self, focus: bool, view: Option<&str>) -> Result<(), AppError> {
        let exists = self.lock().windows.contains_key(&WindowLabel::Main);
        if exists {
            self.open_dashboard(focus)?;
            if let Some(view) = view {
                let app = self.lock().app.clone();
                if let Err(error) = app.emit_to("main", "navigate", view) {
                    tracing::debug!(error = %error, "navigate emit failed");
                }
            }
            return Ok(());
        }
        if let Some(view) = view {
            if matches!(view, "overview" | "settings" | "wellbeing") {
                self.lock().pending_main_view = Some(view.to_owned());
            }
        }
        self.open_dashboard(focus)
    }

    /// Closes (destroys) the dashboard; the app stays alive in the tray/widget.
    pub fn close_dashboard(&self) -> Result<(), AppError> {
        let mut inner = self.lock();
        if inner.windows.contains_key(&WindowLabel::Main) {
            if let Some(state) = Self::state_from_window(&inner, WindowLabel::Main) {
                inner.saved.insert(WindowLabel::Main, state.clone());
                self.persist_saved_state(WindowLabel::Main, state);
            }
        }
        if let Some(entry) = inner.windows.remove(&WindowLabel::Main) {
            if let Err(error) = entry.window.destroy() {
                tracing::debug!(error = %error, "dashboard destroy returned an error");
            }
        }
        self.reconcile_locked(&mut inner);
        Ok(())
    }

    pub fn open_relax(&self) -> Result<(), AppError> {
        let mut inner = self.lock();
        if inner.windows.contains_key(&WindowLabel::Relax) {
            if let Some(entry) = inner.windows.get_mut(&WindowLabel::Relax) {
                let _ = entry.window.show();
                let _ = entry.window.unminimize();
                let _ = entry.window.set_focus();
                entry.shown = true;
                entry.visible = true;
            }
        } else {
            self.create_window_locked(&mut inner, WindowLabel::Relax)?;
            if let Some(entry) = inner.windows.get_mut(&WindowLabel::Relax) {
                let _ = entry.window.show();
                let _ = entry.window.set_focus();
                entry.shown = true;
                entry.visible = true;
            }
        }
        self.reconcile_locked(&mut inner);
        Ok(())
    }

    pub fn close_relax(&self) -> Result<(), AppError> {
        let mut inner = self.lock();
        if let Some(entry) = inner.windows.remove(&WindowLabel::Relax) {
            let _ = entry.window.destroy();
        }
        self.reconcile_locked(&mut inner);
        Ok(())
    }

    /// Minimizes the widget cleanly into the native system bar / tray when a
    /// tray host is active (Windows taskbar, macOS Menu Bar, Linux AppIndicator
    /// / SNI panel) so zero floating windows obstruct the desktop. Falls back
    /// to a compact pill only on desktops with no tray host at all.
    pub fn hide_widget(&self) -> Result<(), AppError> {
        let tray_available = blay_platform::tray_host_available();
        let (app, tray_widget_visible) = {
            let mut inner = self.lock();
            if !inner.widget_collapsed {
                if let Some(state) = Self::state_from_window(&inner, WindowLabel::Widget) {
                    inner.saved.insert(WindowLabel::Widget, state.clone());
                    self.persist_saved_state(WindowLabel::Widget, state);
                }
            }
            if tray_available {
                inner.widget_manually_hidden = true;
                inner.widget_collapsed = false;
            } else {
                inner.widget_manually_hidden = false;
                inner.widget_collapsed = true;
                if let Some(entry) = inner.windows.get(&WindowLabel::Widget) {
                    Self::present_widget(&inner, &entry.window);
                }
            }
            self.reconcile_locked(&mut inner);
            let visible = inner
                .windows
                .get(&WindowLabel::Widget)
                .is_some_and(|entry| entry.visible)
                && !inner.widget_collapsed;
            (inner.app.clone(), visible)
        };
        if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
            tray.set_widget_visible(tray_widget_visible);
        }
        Ok(())
    }

    /// Restores the full widget card from the system bar / tray or compact
    /// pill. If the dashboard or Relax window is open it is closed first so the
    /// widget action is not cancelled by `dashboard_or_relax_open`.
    pub fn show_widget(&self) -> Result<(), AppError> {
        let (app, tray_widget_visible) = {
            let mut inner = self.lock();
            inner.widget_manually_hidden = false;
            inner.widget_collapsed = false;
            if inner.windows.contains_key(&WindowLabel::Main) {
                if let Some(entry) = inner.windows.remove(&WindowLabel::Main) {
                    let _ = entry.window.destroy();
                }
            }
            if let Some(entry) = inner.windows.remove(&WindowLabel::Relax) {
                let _ = entry.window.destroy();
            }
            if let Some(entry) = inner.windows.get(&WindowLabel::Widget) {
                Self::present_widget(&inner, &entry.window);
            }
            self.reconcile_locked(&mut inner);
            let visible = inner
                .windows
                .get(&WindowLabel::Widget)
                .is_some_and(|entry| entry.visible)
                && !inner.widget_collapsed;
            (inner.app.clone(), visible)
        };
        if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
            tray.set_widget_visible(tray_widget_visible);
        }
        Ok(())
    }

    /// Toggles the widget between its visible floating card and minimized
    /// system-bar / tray state (used by single-click tray actions).
    pub fn toggle_widget(&self) -> Result<(), AppError> {
        let currently_shown = {
            let inner = self.lock();
            inner
                .windows
                .get(&WindowLabel::Widget)
                .is_some_and(|entry| entry.visible)
                && !inner.widget_collapsed
        };
        if currently_shown {
            self.hide_widget()
        } else {
            self.show_widget()
        }
    }

    pub fn widget_collapsed(&self) -> bool {
        self.lock().widget_collapsed
    }

    fn minimize_main(&self) -> Result<(), AppError> {
        let inner = self.lock();
        if let Some(entry) = inner.windows.get(&WindowLabel::Main) {
            if let Err(error) = entry.window.minimize() {
                return Err(window_error("minimize dashboard", error));
            }
        }
        Ok(())
    }

    fn minimize_to_widget(&self) -> Result<(), AppError> {
        let mut inner = self.lock();
        // If Auto-hide can't reveal the widget (fullscreen active), minimize
        // the dashboard normally instead of leaving the user with nothing.
        let widget_would_hide = inner.settings.display_mode == DisplayMode::TrayOnly
            || (inner.settings.display_mode == DisplayMode::AutoHide && inner.fullscreen_active);
        if widget_would_hide {
            if let Some(entry) = inner.windows.get(&WindowLabel::Main) {
                let _ = entry.window.minimize();
            }
            return Ok(());
        }
        inner.widget_manually_hidden = false;
        inner.widget_collapsed = false;
        if let Some(state) = Self::state_from_window(&inner, WindowLabel::Main) {
            inner.saved.insert(WindowLabel::Main, state.clone());
            self.persist_saved_state(WindowLabel::Main, state);
        }
        if let Some(entry) = inner.windows.remove(&WindowLabel::Main) {
            let _ = entry.window.destroy();
        }
        self.reconcile_locked(&mut inner);
        let app = inner.app.clone();
        let tray_widget_visible = inner
            .windows
            .get(&WindowLabel::Widget)
            .is_some_and(|entry| entry.visible)
            && !inner.widget_collapsed;
        drop(inner);
        if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
            tray.set_widget_visible(tray_widget_visible);
        }
        Ok(())
    }

    fn start_dragging(&self) -> Result<(), AppError> {
        let inner = self.lock();
        let Some(entry) = inner.windows.get(&WindowLabel::Widget) else {
            return Ok(());
        };
        if !entry.visible {
            return Ok(());
        }
        entry
            .window
            .start_dragging()
            .map_err(|error| window_error("start widget drag", error))
    }

    /// Starts a native right-edge resize drag for the widget. Tauri's size
    /// hints clamp logical width to 320–640 px and pin height to 92 px; the
    /// debounced `Resized` persistence normalizes and stores the final size.
    fn start_resize_right(&self) -> Result<(), AppError> {
        let inner = self.lock();
        let Some(entry) = inner.windows.get(&WindowLabel::Widget) else {
            return Ok(());
        };
        if !entry.visible {
            return Ok(());
        }
        // `WebviewWindow` does not expose resize dragging directly in Tauri
        // 2.13; the underlying native window does.
        entry
            .window
            .as_ref()
            .window()
            .start_resize_dragging(ResizeDirection::East)
            .map_err(|error| window_error("start widget resize", error))
    }

    /// Handles a native close request for main/widget/relax. Returns true when
    /// the shell handled it (the caller must then prevent the default close).
    pub fn handle_close_request(&self, label: WindowLabel) -> bool {
        match label {
            WindowLabel::Main => {
                let _ = self.close_dashboard();
                true
            }
            WindowLabel::Relax => {
                let _ = self.close_relax();
                true
            }
            WindowLabel::Widget => {
                let _ = self.hide_widget();
                true
            }
        }
    }

    /// Polls foreground fullscreen status outside the `WindowManager` mutex so
    /// slow X11/D-Bus calls never block the GTK main thread.
    fn poll_fullscreen_if_due(&self) -> Option<SensorValue<bool>> {
        let now = Instant::now();
        let monitor = {
            let mut inner = self.lock();
            let should_poll = inner.settings.display_mode == DisplayMode::AutoHide
                && !inner.foreground_permanently_unsupported;
            let poll_due = inner
                .last_fullscreen_poll
                .is_none_or(|previous| now.duration_since(previous) >= FULLSCREEN_POLL_INTERVAL);
            if !should_poll || !poll_due {
                return None;
            }
            inner.last_fullscreen_poll = Some(now);
            Arc::clone(&inner.foreground_monitor)
        };
        Some(monitor.fullscreen_active())
    }

    /// Reconciles native minimize state and (in Auto-hide mode) fullscreen
    /// foreground detection. Must run on the GTK main thread so window APIs
    /// never deadlock against `WindowManager::inner`.
    pub fn tick_maintenance(&self) {
        let fullscreen_sample = self.poll_fullscreen_if_due();
        self.tick_maintenance_on_main(fullscreen_sample);
    }

    fn tick_maintenance_on_main(&self, fullscreen_sample: Option<SensorValue<bool>>) {
        let now = Instant::now();
        let monitor_poll_due = {
            let mut inner = self.lock();
            if inner
                .last_monitor_poll
                .is_none_or(|previous| now.duration_since(previous) >= MONITOR_POLL_INTERVAL)
            {
                inner.last_monitor_poll = Some(now);
                true
            } else {
                false
            }
        };
        if monitor_poll_due {
            self.refresh_monitors();
        }

        let due: Vec<WindowLabel> = {
            let mut pending = self.pending.lock().unwrap_or_else(|p| p.into_inner());
            let labels: Vec<WindowLabel> = pending
                .iter()
                .filter(|(_, deadline)| **deadline <= now)
                .map(|(label, _)| *label)
                .collect();
            for label in &labels {
                pending.remove(label);
            }
            labels
        };
        if !due.is_empty() {
            let mut inner = self.lock();
            let mut widget_geometry_changed = false;
            for label in due {
                let Some(mut state) = Self::state_from_window(&inner, label) else {
                    continue;
                };
                if label == WindowLabel::Widget && inner.widget_collapsed {
                    // The saved geometry always describes the expanded card;
                    // while collapsed only the pill's position may move.
                    if let Some(previous) = inner.saved.get(&label).cloned() {
                        state.width = previous.width;
                        state.height = previous.height;
                        state.scale_factor = previous.scale_factor;
                        if state.monitor_name.is_none() {
                            state.monitor_name = previous.monitor_name;
                        }
                    }
                    inner.saved.insert(label, state.clone());
                    self.persist_saved_state(label, state);
                    continue;
                }
                if label == WindowLabel::Widget {
                    let (width, height) =
                        clamp_widget_physical_size(state.scale_factor, state.width, state.height);
                    if width != state.width || height != state.height {
                        if let Some(entry) = inner.windows.get(&label) {
                            if let Err(error) = entry
                                .window
                                .set_size(Size::Physical(PhysicalSize::new(width, height)))
                            {
                                tracing::debug!(error = %error, "widget size clamp failed");
                            }
                        }
                        state.width = width;
                        state.height = height;
                    }
                    let next_logical = f64::from(state.width) / state.scale_factor.max(0.25);
                    widget_geometry_changed = inner
                        .saved
                        .get(&label)
                        .map(|saved| {
                            (f64::from(saved.width) / saved.scale_factor.max(0.25) - next_logical)
                                .abs()
                                > 0.01
                        })
                        .unwrap_or(true);
                }
                inner.saved.insert(label, state.clone());
                self.persist_saved_state(label, state);
            }
            if widget_geometry_changed {
                self.emit_window_state(&inner);
            }
        }

        let mut inner = self.lock();
        let mut visibility_changed = false;
        for label in [WindowLabel::Main, WindowLabel::Relax] {
            if let Some(entry) = inner.windows.get_mut(&label) {
                let minimized = entry.window.is_minimized().unwrap_or(false);
                let effective = entry.shown && !minimized;
                if entry.visible != effective {
                    entry.visible = effective;
                    visibility_changed = true;
                }
            }
        }

        if let Some(sample) = fullscreen_sample {
            match sample {
                SensorValue::Available(active) => {
                    let changed =
                        inner.fullscreen_active != active || inner.foreground_unavailable.is_some();
                    inner.fullscreen_active = active;
                    inner.foreground_unavailable = None;
                    if changed {
                        visibility_changed = true;
                    }
                }
                SensorValue::Unavailable(reason) => {
                    if matches!(
                        reason,
                        UnavailabilityReason::NotSupported
                            | UnavailabilityReason::NotImplementedOnOs
                    ) {
                        inner.foreground_permanently_unsupported = true;
                    }
                    let code = reason.code();
                    let changed =
                        inner.fullscreen_active || inner.foreground_unavailable != Some(code);
                    inner.fullscreen_active = false;
                    inner.foreground_unavailable = Some(code);
                    if changed {
                        visibility_changed = true;
                    }
                }
            }
        }

        if visibility_changed {
            self.reconcile_locked(&mut inner);
        }
    }

    fn start_background_tasks(&self, cancel: CancellationToken) {
        let manager = self.clone();
        tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval_at(
                tokio::time::Instant::now() + BACKGROUND_TICK,
                BACKGROUND_TICK,
            );
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    biased;
                    _ = cancel.cancelled() => break,
                    _ = interval.tick() => {
                        if manager.maintenance_in_flight.swap(true, Ordering::AcqRel) {
                            continue;
                        }
                        let fs = tokio::task::spawn_blocking({
                            let m = manager.clone();
                            move || m.poll_fullscreen_if_due()
                        })
                        .await
                        .ok()
                        .flatten();
                        let app = manager.lock().app.clone();
                        let m = manager.clone();
                        if let Err(error) = app.run_on_main_thread(move || {
                            m.tick_maintenance_on_main(fs);
                            m.maintenance_in_flight.store(false, Ordering::Release);
                        }) {
                            tracing::debug!(error = %error, "maintenance dispatch to main thread failed");
                            manager.maintenance_in_flight.store(false, Ordering::Release);
                        }
                    }
                }
            }
        });
    }

    /// Flushes pending geometry immediately during shutdown.
    pub fn flush_all_now(&self) {
        let labels: Vec<WindowLabel> = {
            let mut pending = self.pending.lock().unwrap_or_else(|p| p.into_inner());
            let labels = pending.keys().copied().collect();
            pending.clear();
            labels
        };
        let mut inner = self.lock();
        for label in labels {
            if matches!(label, WindowLabel::Main | WindowLabel::Widget) {
                if let Some(state) = Self::state_from_window(&inner, label) {
                    inner.saved.insert(label, state.clone());
                    self.persist_saved_state(label, state);
                }
            }
        }
    }

    pub fn subscribe_visibility(&self) -> watch::Receiver<HashMap<WindowLabel, bool>> {
        self.visibility_tx.subscribe()
    }

    pub fn visibility_map(&self) -> HashMap<WindowLabel, bool> {
        self.lock()
            .windows
            .iter()
            .map(|(label, entry)| (*label, entry.visible))
            .collect()
    }

    /// Current effective widget metrics for the frontend.
    pub fn widget_metrics(&self) -> WidgetGeometryDto {
        let inner = self.lock();
        let width_logical = inner
            .saved
            .get(&WindowLabel::Widget)
            .map(|state| f64::from(state.width) / state.scale_factor.max(0.25))
            .unwrap_or(WIDGET_WIDTH_DEFAULT)
            .clamp(WIDGET_WIDTH_MIN, WIDGET_WIDTH_MAX);
        WidgetGeometryDto {
            width_logical,
            opacity: inner.settings.widget_opacity,
            always_on_top: inner.settings.widget_always_on_top,
        }
    }

    /// Validates and applies a logical widget width (320–640 px). Position and
    /// resolution are resolved against the current monitor layout and persisted
    /// in the `window_state` table.
    pub fn set_widget_width(&self, logical_width: f64) -> Result<WidgetGeometryDto, AppError> {
        if !logical_width.is_finite()
            || !(WIDGET_WIDTH_MIN..=WIDGET_WIDTH_MAX).contains(&logical_width)
        {
            return Err(AppError::validation(
                "Widget width must be between 320 and 640 pixels.",
            ));
        }
        let rounded = logical_width.round();
        let mut inner = self.lock();
        let saved = inner.saved.get(&WindowLabel::Widget).cloned();
        let rect = resolve_widget_rect(
            saved.as_ref(),
            &inner.monitors,
            Some(rounded),
            WIDGET_WIDTH_MIN,
            WIDGET_WIDTH_MAX,
            WIDGET_HEIGHT_LOGICAL,
            24,
            inner.positioning_supported,
        );
        let state = SavedWindowState {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
            monitor_name: rect.monitor_name.clone(),
            scale_factor: rect.scale_factor,
        };
        inner.saved.insert(WindowLabel::Widget, state.clone());

        if !inner.widget_collapsed {
            if let Some(entry) = inner.windows.get(&WindowLabel::Widget) {
                apply_rect(&entry.window, &rect);
            }
        }
        self.persist_saved_state(WindowLabel::Widget, state);
        let metrics = WidgetGeometryDto {
            width_logical: rounded,
            opacity: inner.settings.widget_opacity,
            always_on_top: inner.settings.widget_always_on_top,
        };
        self.publish_visibility(&inner);
        self.emit_window_state(&inner);
        Ok(metrics)
    }

    fn create_window_locked(
        &self,
        inner: &mut WindowManagerInner,
        label: WindowLabel,
    ) -> Result<(), AppError> {
        if inner.windows.contains_key(&label) {
            return Ok(());
        }
        let saved = inner.saved.get(&label).cloned();
        let mut url = format!("/?window={}", label.as_str());
        if label == WindowLabel::Main {
            if let Some(view) = inner.pending_main_view.take() {
                url = format!("/?window=main&view={view}");
            }
        }
        let app = inner.app.clone();

        let window = match label {
            WindowLabel::Main => {
                let builder =
                    WebviewWindowBuilder::new(&app, label.as_str(), WebviewUrl::App(url.into()))
                        .title("blay.me")
                        .inner_size(1080.0, 740.0)
                        .min_inner_size(760.0, 520.0)
                        .resizable(true)
                        .decorations(true)
                        .transparent(false)
                        .visible(false);
                let window = builder
                    .build()
                    .map_err(|error| window_error("create dashboard", error))?;
                let rect = resolve_main_rect(
                    saved.as_ref(),
                    &inner.monitors,
                    1080.0,
                    740.0,
                    760.0,
                    520.0,
                    24,
                    inner.positioning_supported,
                );
                apply_rect(&window, &rect);
                window
            }
            WindowLabel::Widget => {
                let collapsed = inner.widget_collapsed;
                let (inner_w, inner_h, min_w, min_h, max_w, max_h) = if collapsed {
                    (
                        WIDGET_PILL_WIDTH_LOGICAL,
                        WIDGET_PILL_HEIGHT_LOGICAL,
                        WIDGET_PILL_WIDTH_LOGICAL,
                        WIDGET_PILL_HEIGHT_LOGICAL,
                        WIDGET_PILL_WIDTH_LOGICAL,
                        WIDGET_PILL_HEIGHT_LOGICAL,
                    )
                } else {
                    (
                        WIDGET_WIDTH_DEFAULT,
                        WIDGET_HEIGHT_LOGICAL,
                        WIDGET_WIDTH_MIN,
                        WIDGET_HEIGHT_LOGICAL,
                        WIDGET_WIDTH_MAX,
                        WIDGET_HEIGHT_LOGICAL,
                    )
                };
                let mut builder =
                    WebviewWindowBuilder::new(&app, label.as_str(), WebviewUrl::App(url.into()))
                        .title("blay.me Widget")
                        .inner_size(inner_w, inner_h)
                        .min_inner_size(min_w, min_h)
                        .max_inner_size(max_w, max_h)
                        .resizable(true)
                        .decorations(false)
                        .transparent(inner.transparency_supported)
                        .shadow(false)
                        .always_on_top(inner.settings.widget_always_on_top)
                        .skip_taskbar(true)
                        .visible(false);
                if inner.transparency_supported {
                    builder = builder.background_color(tauri::window::Color(0, 0, 0, 0));
                }
                let window = builder
                    .build()
                    .map_err(|error| window_error("create widget", error))?;
                let rect = Self::widget_rect(inner, collapsed);
                apply_rect(&window, &rect);
                if let Err(error) = window.set_always_on_top(inner.settings.widget_always_on_top) {
                    tracing::debug!(error = %error, "could not set widget always-on-top");
                }
                window
            }
            WindowLabel::Relax => {
                let builder =
                    WebviewWindowBuilder::new(&app, label.as_str(), WebviewUrl::App(url.into()))
                        .title("blay.me — Relax")
                        .inner_size(960.0, 640.0)
                        .min_inner_size(640.0, 420.0)
                        .resizable(true)
                        .decorations(false)
                        .fullscreen(true)
                        .transparent(false)
                        .visible(false);
                let window = builder
                    .build()
                    .map_err(|error| window_error("create relax window", error))?;
                let monitors = &inner.monitors;
                if let Some(monitor) = monitors.iter().find(|m| m.is_primary).or(monitors.first()) {
                    let scale = monitor.scale_factor.max(0.25);
                    let width = ((960.0 * scale).round() as u32).min(monitor.width);
                    let height = ((640.0 * scale).round() as u32).min(monitor.height);
                    let rect = PhysicalRect {
                        x: monitor.x + (monitor.width.saturating_sub(width) / 2) as i32,
                        y: monitor.y + (monitor.height.saturating_sub(height) / 2) as i32,
                        width,
                        height,
                        monitor_name: monitor.name.clone(),
                        scale_factor: scale,
                    };
                    apply_rect(&window, &rect);
                }
                window
            }
        };

        let pending = Arc::clone(&self.pending);
        window.on_window_event(move |event| match event {
            tauri::WindowEvent::Moved(_)
            | tauri::WindowEvent::Resized(_)
            | tauri::WindowEvent::ScaleFactorChanged { .. } => {
                if matches!(label, WindowLabel::Main | WindowLabel::Widget) {
                    let mut map = pending.lock().unwrap_or_else(|p| p.into_inner());
                    map.insert(label, Instant::now() + GEOMETRY_SAVE_DEBOUNCE);
                }
            }
            _ => {}
        });

        inner.windows.insert(
            label,
            WindowEntry {
                window,
                visible: false,
                shown: false,
                always_on_top: label == WindowLabel::Widget && inner.settings.widget_always_on_top,
            },
        );
        Ok(())
    }

    fn compute_widget_reasons(inner: &WindowManagerInner) -> HiddenReasons {
        let mut reasons = HiddenReasons::new();
        if inner.settings.display_mode == DisplayMode::TrayOnly {
            reasons.insert(HideReason::TrayOnly);
        }
        if inner.widget_manually_hidden {
            reasons.insert(HideReason::Manual);
        }
        if inner.settings.display_mode == DisplayMode::AutoHide && inner.fullscreen_active {
            reasons.insert(HideReason::Fullscreen);
        }
        let main_visible = inner
            .windows
            .get(&WindowLabel::Main)
            .is_some_and(|entry| entry.visible);
        let relax_visible = inner
            .windows
            .get(&WindowLabel::Relax)
            .is_some_and(|entry| entry.visible);
        if main_visible || relax_visible {
            reasons.insert(HideReason::DashboardOrRelaxOpen);
        }
        reasons
    }

    /// Resolves the widget rectangle for the current presentation. The saved
    /// state always stores the expanded card geometry; the collapsed pill is
    /// anchored to the card's top-right corner so it stays where the widget was.
    fn widget_rect(inner: &WindowManagerInner, collapsed: bool) -> PhysicalRect {
        let saved = inner.saved.get(&WindowLabel::Widget);
        if collapsed {
            let anchored = saved.cloned().map(|mut state| {
                let scale = state.scale_factor.max(0.25);
                let pill_width = (WIDGET_PILL_WIDTH_LOGICAL * scale).round().max(1.0) as u32;
                let shift = i64::from(state.width) - i64::from(pill_width);
                state.x = (i64::from(state.x) + shift.max(0)) as i32;
                state
            });
            resolve_widget_rect(
                anchored.as_ref(),
                &inner.monitors,
                Some(WIDGET_PILL_WIDTH_LOGICAL),
                WIDGET_PILL_WIDTH_LOGICAL,
                WIDGET_PILL_WIDTH_LOGICAL,
                WIDGET_PILL_HEIGHT_LOGICAL,
                24,
                inner.positioning_supported,
            )
        } else {
            resolve_widget_rect(
                saved,
                &inner.monitors,
                None,
                WIDGET_WIDTH_MIN,
                WIDGET_WIDTH_MAX,
                WIDGET_HEIGHT_LOGICAL,
                24,
                inner.positioning_supported,
            )
        }
    }

    /// Applies the pill or full-card size hints and rectangle to the live
    /// widget window.
    fn present_widget(inner: &WindowManagerInner, window: &WebviewWindow) {
        let collapsed = inner.widget_collapsed;
        let rect = Self::widget_rect(inner, collapsed);
        let (min_w, min_h, max_w, max_h) = if collapsed {
            (
                WIDGET_PILL_WIDTH_LOGICAL,
                WIDGET_PILL_HEIGHT_LOGICAL,
                WIDGET_PILL_WIDTH_LOGICAL,
                WIDGET_PILL_HEIGHT_LOGICAL,
            )
        } else {
            (
                WIDGET_WIDTH_MIN,
                WIDGET_HEIGHT_LOGICAL,
                WIDGET_WIDTH_MAX,
                WIDGET_HEIGHT_LOGICAL,
            )
        };
        // Shrinking sets min before max; growing sets max before min so the
        // min/max range never has to invert in between.
        let bounds = if collapsed {
            [
                window.set_min_size(Some(Size::Logical(LogicalSize::new(min_w, min_h)))),
                window.set_max_size(Some(Size::Logical(LogicalSize::new(max_w, max_h)))),
            ]
        } else {
            [
                window.set_max_size(Some(Size::Logical(LogicalSize::new(max_w, max_h)))),
                window.set_min_size(Some(Size::Logical(LogicalSize::new(min_w, min_h)))),
            ]
        };
        for result in bounds {
            if let Err(error) = result {
                tracing::debug!(error = %error, "could not apply widget size bounds");
            }
        }
        apply_rect(window, &rect);
    }

    fn reconcile(&self) {
        let (app, tray_widget_visible) = {
            let mut inner = self.lock();
            self.reconcile_locked(&mut inner);
            let visible = inner
                .windows
                .get(&WindowLabel::Widget)
                .is_some_and(|entry| entry.visible)
                && !inner.widget_collapsed;
            (inner.app.clone(), visible)
        };
        if let Some(tray) = app.try_state::<crate::tray::TrayMenuState>() {
            tray.set_widget_visible(tray_widget_visible);
        }
    }

    fn reconcile_locked(&self, inner: &mut WindowManagerInner) {
        let reasons = Self::compute_widget_reasons(inner);
        let should_show = reasons.is_empty();
        let widget_exists = inner.windows.contains_key(&WindowLabel::Widget);

        if should_show && !widget_exists {
            if let Err(error) = self.create_window_locked(inner, WindowLabel::Widget) {
                tracing::error!(error = %error, "could not create widget window");
            }
        }

        let mut widget_just_shown = false;
        if let Some(entry) = inner.windows.get_mut(&WindowLabel::Widget) {
            if should_show && !entry.visible {
                if let Err(error) = entry.window.show() {
                    tracing::warn!(error = %error, "could not show widget");
                } else {
                    entry.shown = true;
                    entry.visible = true;
                    widget_just_shown = true;
                }
            } else if !should_show && entry.visible {
                if let Err(error) = entry.window.hide() {
                    tracing::warn!(error = %error, "could not hide widget");
                }
                entry.shown = false;
                entry.visible = false;
                // Flush geometry before hiding is unnecessary because events
                // are still delivered; the debounce task persists them.
            }
        }
        if widget_just_shown {
            if let Some(entry) = inner.windows.get(&WindowLabel::Widget) {
                Self::present_widget(inner, &entry.window);
            }
        }

        self.publish_visibility(inner);
        self.emit_window_state(inner);
    }

    fn publish_visibility(&self, inner: &WindowManagerInner) {
        let mut map = HashMap::new();
        for label in WindowLabel::ALL {
            let visible = inner.windows.get(&label).is_some_and(|entry| entry.visible);
            map.insert(label, visible);
        }
        self.visibility_tx.send_if_modified(|current| {
            if *current == map {
                false
            } else {
                *current = map;
                true
            }
        });
    }

    fn emit_window_state(&self, inner: &WindowManagerInner) {
        let width_logical = inner
            .saved
            .get(&WindowLabel::Widget)
            .map(|state| f64::from(state.width) / state.scale_factor.max(0.25))
            .unwrap_or(WIDGET_WIDTH_DEFAULT)
            .clamp(WIDGET_WIDTH_MIN, WIDGET_WIDTH_MAX);
        let reasons = Self::compute_widget_reasons(inner);
        let event = WindowStateEvent {
            display_mode: inner.settings.display_mode,
            widget: WidgetGeometryDto {
                width_logical,
                opacity: inner.settings.widget_opacity,
                always_on_top: inner.settings.widget_always_on_top,
            },
            widget_hidden_reasons: reasons.reasons().into_iter().map(hide_reason_str).collect(),
            widget_visible: inner
                .windows
                .get(&WindowLabel::Widget)
                .is_some_and(|entry| entry.visible),
            widget_collapsed: inner.widget_collapsed,
            main_visible: inner
                .windows
                .get(&WindowLabel::Main)
                .is_some_and(|entry| entry.visible),
            relax_visible: inner
                .windows
                .get(&WindowLabel::Relax)
                .is_some_and(|entry| entry.visible),
        };

        for label in WindowLabel::ALL {
            if inner.windows.get(&label).is_some_and(|entry| entry.visible) {
                if let Err(error) = inner.app.emit_to(label.as_str(), "window:state", &event) {
                    tracing::debug!(error = %error, window = label.as_str(), "window:state emit failed");
                }
            }
        }
    }

    fn state_from_window(
        inner: &WindowManagerInner,
        label: WindowLabel,
    ) -> Option<SavedWindowState> {
        let entry = inner.windows.get(&label)?;
        let fallback = inner.saved.get(&label);
        // Wayland returns meaningless origins (e.g. 0,0) that would overwrite
        // valid geometry; keep the previous saved origin in that case.
        let position = if inner.positioning_supported {
            entry.window.outer_position().ok()
        } else {
            None
        };
        let size = entry.window.inner_size().ok()?;
        if size.width == 0 || size.height == 0 {
            return None;
        }
        let scale_factor = entry
            .window
            .scale_factor()
            .ok()
            .or_else(|| fallback.map(|state| state.scale_factor))
            .unwrap_or(1.0)
            .max(0.25);
        let monitor_name = entry
            .window
            .current_monitor()
            .ok()
            .flatten()
            .and_then(|monitor| monitor.name().cloned())
            .or_else(|| fallback.and_then(|state| state.monitor_name.clone()));
        Some(SavedWindowState {
            x: position
                .map(|p| p.x)
                .or_else(|| fallback.map(|s| s.x))
                .unwrap_or(0),
            y: position
                .map(|p| p.y)
                .or_else(|| fallback.map(|s| s.y))
                .unwrap_or(0),
            width: size.width,
            height: size.height,
            monitor_name,
            scale_factor,
        })
    }

    fn persist_saved_state(&self, label: WindowLabel, state: SavedWindowState) {
        let client = self.db_client.clone();
        let key = label.as_str();
        let now = unix_now();
        if let Err(error) = client.submit(move |conn| save_window_state(conn, key, &state, now)) {
            tracing::warn!(error = %error, label = key, "window geometry could not be queued");
        }
    }
}

fn monitors_equal(a: &[MonitorInfo], b: &[MonitorInfo]) -> bool {
    a.len() == b.len() && a.iter().all(|monitor| b.contains(monitor))
}

/// Clamps a physical widget size to 320–640 logical px wide and 92 logical px
/// tall. Guards against window managers that ignore Tauri size hints.
fn clamp_widget_physical_size(scale_factor: f64, width: u32, height: u32) -> (u32, u32) {
    let scale = if scale_factor.is_finite() {
        scale_factor.max(0.25)
    } else {
        1.0
    };
    let logical_width = (f64::from(width) / scale).clamp(WIDGET_WIDTH_MIN, WIDGET_WIDTH_MAX);
    let clamped_width = (logical_width * scale).round().max(1.0) as u32;
    let clamped_height = (WIDGET_HEIGHT_LOGICAL * scale).round().max(1.0) as u32;
    let _ = height;
    (clamped_width, clamped_height)
}

fn saved_from_rect(rect: &PhysicalRect) -> SavedWindowState {
    SavedWindowState {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
        monitor_name: rect.monitor_name.clone(),
        scale_factor: rect.scale_factor,
    }
}

fn current_monitors(app: &AppHandle) -> Vec<MonitorInfo> {
    let monitors = match app.available_monitors() {
        Ok(monitors) => monitors,
        Err(error) => {
            tracing::warn!(error = %error, "available monitors could not be listed");
            return Vec::new();
        }
    };
    let primary = app.primary_monitor().ok().flatten();
    let primary_name = primary.and_then(|monitor| monitor.name().cloned());

    monitors
        .into_iter()
        .map(|monitor| {
            let name = monitor.name().cloned();
            let full_position = monitor.position();
            let full_size = monitor.size();
            let work = monitor.work_area();
            // Clamp against the work area so panels/top bars/taskbars never
            // overlap the window. Fall back to the full monitor when the
            // platform reports an empty/invalid work area.
            let work_valid = work.size.width > 0
                && work.size.height > 0
                && work.size.width <= full_size.width
                && work.size.height <= full_size.height;
            let (x, y, width, height) = if work_valid {
                (
                    work.position.x,
                    work.position.y,
                    work.size.width,
                    work.size.height,
                )
            } else {
                (
                    full_position.x,
                    full_position.y,
                    full_size.width,
                    full_size.height,
                )
            };
            MonitorInfo {
                is_primary: match (&name, &primary_name) {
                    (Some(name), Some(primary)) => name == primary,
                    _ => full_position.x == 0 && full_position.y == 0,
                },
                name,
                x,
                y,
                width,
                height,
                scale_factor: monitor.scale_factor(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(name: &str, x: i32, width: u32, primary: bool) -> MonitorInfo {
        MonitorInfo {
            name: Some(name.to_owned()),
            x,
            y: 0,
            width,
            height: 1080,
            scale_factor: 1.0,
            is_primary: primary,
        }
    }

    #[test]
    fn widget_physical_size_is_clamped_to_logical_bounds() {
        assert_eq!(clamp_widget_physical_size(1.0, 200, 412), (320, 412));
        assert_eq!(clamp_widget_physical_size(1.0, 800, 400), (640, 412));
        assert_eq!(clamp_widget_physical_size(1.0, 380, 412), (380, 412));
        // At 150% scale: 300 px = 200 logical → 320 logical (480 px); height pinned.
        assert_eq!(clamp_widget_physical_size(1.5, 300, 300), (480, 618));
        // At 200% scale: 640 px = 320 logical stays; 1400 px = 700 logical → 640 (1280 px).
        assert_eq!(clamp_widget_physical_size(2.0, 640, 824), (640, 824));
        assert_eq!(clamp_widget_physical_size(2.0, 1400, 850), (1280, 824));
    }

    #[test]
    fn monitor_layout_comparison_ignores_enumeration_order() {
        let a = vec![
            monitor("eDP-1", 0, 1920, true),
            monitor("HDMI-1", 1920, 2560, false),
        ];
        let b = vec![
            monitor("HDMI-1", 1920, 2560, false),
            monitor("eDP-1", 0, 1920, true),
        ];
        assert!(monitors_equal(&a, &b));

        let removed = vec![monitor("eDP-1", 0, 1920, true)];
        assert!(!monitors_equal(&a, &removed));

        let moved = vec![
            monitor("eDP-1", 0, 1920, true),
            monitor("HDMI-1", 2048, 2560, false),
        ];
        assert!(!monitors_equal(&a, &moved));
    }
}
