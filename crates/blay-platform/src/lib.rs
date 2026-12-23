//! Platform adapters for blay.me: `LinuxProvider`, `WindowsProvider`, and
//! `MacOSProvider` implement the ports declared in `blay-core`.
//!
//! Phase 2 ships the shared `sysinfo` probe for all desktop OSes, richer
//! Linux sysfs probes (battery, thermal/fan, GPU best-effort), and X11 EWMH
//! fullscreen detection. Sensors a platform/session cannot expose are reported
//! as `Unavailable(reason)`; Windows/macOS specific probes follow in later
//! phases and are labelled honestly.

#![forbid(unsafe_code)]

pub mod foreground;
pub mod sysinfo_probe;
pub mod wellbeing;

#[cfg(target_os = "linux")]
pub mod linux;

use std::sync::Arc;

use blay_core::ports::{ForegroundMonitor, SystemProvider};

/// Creates the `SystemProvider` for the target operating system.
pub fn platform_provider() -> Arc<dyn SystemProvider> {
    #[cfg(target_os = "linux")]
    {
        Arc::new(linux::LinuxProvider::new())
    }
    #[cfg(not(target_os = "linux"))]
    {
        Arc::new(sysinfo_probe::SysinfoProbe::new())
    }
}

/// Creates the foreground fullscreen monitor for the current session.
pub fn foreground_monitor() -> Arc<dyn ForegroundMonitor> {
    foreground::platform_foreground_monitor()
}

/// Creates the native wellbeing monitors (idle, session lock/suspend, DND).
pub fn wellbeing_monitors() -> blay_core::ports::WellbeingMonitors {
    wellbeing::platform_wellbeing_monitors()
}

/// Capability snapshot for wellbeing integrations probed from the monitors.
pub fn wellbeing_capabilities(
    monitors: &blay_core::ports::WellbeingMonitors,
) -> Vec<blay_core::model::capability::Capability> {
    use blay_core::model::capability::{Capability, CapabilityId};
    use blay_core::model::sensor::SensorValue;

    fn capability<T>(id: CapabilityId, value: &SensorValue<T>) -> Capability {
        match value {
            SensorValue::Available(_) => Capability::available(id),
            SensorValue::Unavailable(reason) => Capability::unavailable(id, *reason),
        }
    }

    let idle = monitors.idle.idle_seconds();
    let locked = monitors.session.locked();
    let dnd = monitors.dnd.dnd_active();
    vec![
        capability(CapabilityId::IdleDetection, &idle),
        capability(CapabilityId::LockDetection, &locked),
        if monitors.session.suspend_supported() {
            Capability::available(CapabilityId::SuspendDetection)
        } else {
            Capability::unavailable(
                CapabilityId::SuspendDetection,
                locked
                    .reason()
                    .unwrap_or(blay_core::model::sensor::UnavailabilityReason::NotSupported),
            )
        },
        capability(CapabilityId::Dnd, &dnd),
    ]
}

/// Whether the current session supports transparent/rounded windows
/// (ADR-0006, AC-WIDGET-11). On X11 without a compositing manager this
/// returns `false` so the widget uses an opaque solid card fallback.
pub fn transparency_supported() -> bool {
    #[cfg(target_os = "linux")]
    {
        foreground::linux::compositor_active()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

/// Whether a desktop system-tray / top-bar indicator host is currently active
/// so minimizing the widget can hide the window cleanly without losing access.
///
/// Always `true` on Windows (Taskbar tray) and macOS (Menu Bar). On Linux it
/// checks whether a StatusNotifierWatcher (AppIndicator / KDE SNI) or X11
/// system tray selection is currently owned.
pub fn tray_host_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux_tray_host_available()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

#[cfg(target_os = "linux")]
fn linux_tray_host_available() -> bool {
    if dbus_name_has_owner("org.kde.StatusNotifierWatcher") {
        return true;
    }
    x11_system_tray_present()
}

#[cfg(target_os = "linux")]
fn dbus_name_has_owner(name: &str) -> bool {
    use zbus::blocking::{Connection, Proxy};

    let Ok(connection) = Connection::session() else {
        return false;
    };
    let Ok(proxy) = Proxy::new(
        &connection,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    ) else {
        return false;
    };
    proxy
        .call::<_, _, bool>("NameHasOwner", &(name,))
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn x11_system_tray_present() -> bool {
    use x11rb::protocol::xproto::ConnectionExt;

    if matches!(
        foreground::linux::detect_session(),
        foreground::linux::SessionKind::Wayland | foreground::linux::SessionKind::NoDisplay
    ) {
        return false;
    }
    let Ok((conn, screen_num)) = x11rb::connect(None) else {
        return false;
    };
    let atom_name = format!("_NET_SYSTEM_TRAY_S{screen_num}");
    let Ok(cookie) = conn.intern_atom(true, atom_name.as_bytes()) else {
        return false;
    };
    let Ok(reply) = cookie.reply() else {
        return false;
    };
    if reply.atom == x11rb::NONE {
        return false;
    }
    conn.get_selection_owner(reply.atom)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .is_some_and(|owner| owner.owner != x11rb::NONE)
}

/// Human-readable limitations of the current desktop session that the UI must
/// disclose instead of claiming unsupported behaviour works.
pub fn environment_notes() -> Vec<String> {
    #[cfg(target_os = "linux")]
    {
        use foreground::linux::{compositor_active, detect_session, SessionKind};
        let mut notes = match detect_session() {
            SessionKind::Wayland => vec![
                "Wayland session: the compositor controls window positioning and always-on-top. The widget can still be dragged, and its width/opacity are saved.".to_owned(),
                "Wayland session: fullscreen auto-hide detection is unavailable; Auto-hide falls back to Floating.".to_owned(),
                "Wayland session: the desktop pet uses a click-through horizontal stage to walk in, react briefly, and walk away before hiding.".to_owned(),
                "Wayland session: the compositor owns top-level window placement, so pet motion runs inside its click-through stage.".to_owned(),
            ],
            SessionKind::X11 => {
                if compositor_active() {
                    vec![
                        "X11 session: window position restoration and composited widget transparency are supported.".to_owned(),
                    ]
                } else {
                    vec![
                        "X11 session: no compositing manager was detected, so the widget uses an opaque solid card with square corners instead of transparency.".to_owned(),
                    ]
                }
            }
            SessionKind::NoDisplay => vec![
                "No graphical display detected: window positioning and fullscreen detection are unavailable.".to_owned(),
            ],
        };
        if !tray_host_available() {
            notes.push(
                "System tray host (AppIndicator / StatusNotifierWatcher) was not detected: minimizing keeps a compact pill on screen so you can still restore the widget."
                    .to_owned(),
            );
        }
        notes
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// Whether global cursor queries are available in this session. Linux X11 uses
/// `x11rb::query_pointer`; Windows and macOS use Tauri's native `cursor_position`.
/// Wayland intentionally disallows global cursor queries and returns `false`.
pub fn cursor_tracking_supported() -> bool {
    #[cfg(target_os = "linux")]
    {
        matches!(
            foreground::linux::detect_session(),
            foreground::linux::SessionKind::X11
        )
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

/// Best-effort global cursor position in root/screen coordinates.
///
/// Only X11 sessions expose this cheaply; Wayland, headless sessions, and
/// other platforms return `None` so the desktop pet falls back to pointer
/// events inside its own window and never assumes unavailable input access.
pub fn cursor_position() -> Option<(i32, i32)> {
    #[cfg(target_os = "linux")]
    {
        use std::sync::{Mutex, OnceLock};
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::ConnectionExt;
        use x11rb::rust_connection::RustConnection;

        if !matches!(
            foreground::linux::detect_session(),
            foreground::linux::SessionKind::X11
        ) {
            return None;
        }
        static CONNECTION: OnceLock<Mutex<Option<(RustConnection, usize)>>> = OnceLock::new();
        let cell = CONNECTION.get_or_init(|| Mutex::new(x11rb::connect(None).ok()));
        let mut guard = cell.lock().ok()?;
        let query = |entry: &(RustConnection, usize)| -> Option<(i32, i32)> {
            let (conn, screen_num) = entry;
            let screen = conn.setup().roots.get(*screen_num)?;
            let reply = conn.query_pointer(screen.root).ok()?.reply().ok()?;
            reply
                .same_screen
                .then_some((i32::from(reply.root_x), i32::from(reply.root_y)))
        };
        if let Some(entry) = guard.as_ref() {
            if let Some(position) = query(entry) {
                return Some(position);
            }
        }
        // Reconnect once when the cached X11 connection went stale.
        *guard = x11rb::connect(None).ok();
        guard.as_ref().and_then(query)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Whether the current session can position windows programmatically.
pub fn window_positioning_supported() -> bool {
    #[cfg(target_os = "linux")]
    {
        !matches!(
            foreground::linux::detect_session(),
            foreground::linux::SessionKind::Wayland | foreground::linux::SessionKind::NoDisplay
        )
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

#[cfg(test)]
mod tests {
    use blay_core::model::capability::CapabilityId;
    use blay_core::model::sensor::SensorValue;

    #[test]
    fn provider_contract_returns_real_values_or_explicit_unavailability() {
        let provider = super::platform_provider();
        let capabilities = provider.probe_capabilities();
        assert!(capabilities.iter().any(|c| c.id == CapabilityId::CpuUsage));
        assert!(capabilities.iter().any(|c| c.id == CapabilityId::Memory));
        assert!(capabilities
            .iter()
            .all(|c| c.available || c.reason.is_some()));

        let cpu = provider.cpu();
        if let SensorValue::Available(usage) = cpu.usage_pct {
            assert!((0.0..=100.0).contains(&usage), "cpu usage out of range");
        } else {
            assert!(cpu.usage_pct.reason().is_some());
        }
        let memory = provider.memory();
        if let (SensorValue::Available(used), SensorValue::Available(total)) =
            (&memory.used_bytes, &memory.total_bytes)
        {
            assert!(*total > 0 && *used <= *total);
        } else {
            assert!(memory.total_bytes.reason().is_some());
        }

        let battery = provider.battery();
        if let SensorValue::Available(percent) = battery.percent {
            assert!((0.0..=100.0).contains(&percent));
        } else {
            assert!(battery.percent.reason().is_some());
        }
        let thermal = provider.thermal();
        if let SensorValue::Available(celsius) = thermal.hottest_c {
            assert!((-40.0..=200.0).contains(&celsius));
        } else {
            assert!(thermal.hottest_c.reason().is_some());
        }
        let gpu = provider.gpu();
        if let SensorValue::Available(percent) = gpu.usage_pct {
            assert!((0.0..=100.0).contains(&percent));
        } else {
            assert!(gpu.usage_pct.reason().is_some());
        }

        match provider.processes(3) {
            SensorValue::Available(processes) => {
                assert!(processes.len() <= 3);
                for process in processes {
                    assert!(!process.name.is_empty());
                    assert!((0.0..=100.0).contains(&process.cpu_pct));
                }
            }
            SensorValue::Unavailable(reason) => assert!(!reason.code().is_empty()),
        }
        let system = provider.system_info();
        assert!(!system.os_name.is_empty());
        assert!(system.logical_cores > 0);
    }

    #[test]
    fn foreground_monitor_never_panics_and_reports_reasons() {
        let monitor = super::foreground_monitor();
        match monitor.fullscreen_active() {
            SensorValue::Available(_) => {}
            SensorValue::Unavailable(reason) => assert!(!reason.description().is_empty()),
        }
    }
}
