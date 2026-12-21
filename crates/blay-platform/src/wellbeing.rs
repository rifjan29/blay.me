//! Platform wellbeing monitors (ADR-0008): native idle queries, lock/suspend
//! session events, and best-effort Do Not Disturb detection.
//!
//! Linux supports X11 MIT-SCREEN-SAVER idle queries and GNOME Wayland Mutter
//! IdleMonitor over D-Bus. Lock events come from GNOME ScreenSaver/logind
//! D-Bus signals; suspend/resume from logind `PrepareForSleep`. Unsupported
//! sessions return explicit `Unavailable` reasons and never estimate activity
//! from input hooks or process heuristics.

use std::sync::Arc;

use blay_core::ports::WellbeingMonitors;

/// Builds the wellbeing monitors for the current OS/session.
pub fn platform_wellbeing_monitors() -> WellbeingMonitors {
    #[cfg(target_os = "linux")]
    {
        let session = Arc::new(linux::LinuxSessionMonitor::new());
        WellbeingMonitors {
            idle: Arc::new(linux::LinuxIdleMonitor::new()),
            session,
            dnd: Arc::new(linux::GnomeDndMonitor::new()),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        WellbeingMonitors {
            idle: Arc::new(native_idle::NativeIdleMonitor),
            session: Arc::new(unsupported::UnsupportedSession),
            dnd: Arc::new(unsupported::UnsupportedDnd),
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod native_idle {
    use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
    use blay_core::ports::IdleMonitor;

    /// Native Windows (`GetLastInputInfo`) and macOS (`IOHIDSystem HIDIdleTime`)
    /// idle monitor via `system-idle-time` without input hooks or subprocesses.
    pub struct NativeIdleMonitor;

    impl IdleMonitor for NativeIdleMonitor {
        fn idle_seconds(&self) -> SensorValue<u64> {
            match system_idle_time::get_idle_time() {
                Ok(duration) => SensorValue::Available(duration.as_secs()),
                Err(_) => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
            }
        }
    }
}

#[cfg(any(not(target_os = "linux"), test))]
#[allow(dead_code)]
mod unsupported {
    use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
    use blay_core::ports::{DndMonitor, IdleMonitor, SessionEvent, SessionMonitor};

    pub struct UnsupportedIdle;
    impl IdleMonitor for UnsupportedIdle {
        fn idle_seconds(&self) -> SensorValue<u64> {
            SensorValue::Unavailable(UnavailabilityReason::NotImplementedOnOs)
        }
    }

    pub struct UnsupportedSession;
    impl SessionMonitor for UnsupportedSession {
        fn drain_events(&self) -> Vec<SessionEvent> {
            Vec::new()
        }
        fn locked(&self) -> SensorValue<bool> {
            SensorValue::Unavailable(UnavailabilityReason::NotImplementedOnOs)
        }
        fn suspend_supported(&self) -> bool {
            false
        }
    }

    pub struct UnsupportedDnd;
    impl DndMonitor for UnsupportedDnd {
        fn dnd_active(&self) -> SensorValue<bool> {
            SensorValue::Unavailable(UnavailabilityReason::NotImplementedOnOs)
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
    use blay_core::ports::{DndMonitor, IdleMonitor, SessionEvent, SessionMonitor};
    use x11rb::connection::Connection;
    use x11rb::protocol::screensaver::ConnectionExt as ScreensaverExt;
    use zbus::blocking::{Connection as BlockingConnection, Proxy};
    use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

    fn dbus_reason(error: &zbus::Error) -> UnavailabilityReason {
        match error {
            zbus::Error::MethodError(name, _, _) => {
                let text = name.to_string().to_ascii_lowercase();
                if text.contains("serviceunknown")
                    || text.contains("namehasnoowner")
                    || text.contains("unknownmethod")
                    || text.contains("unknownobject")
                {
                    UnavailabilityReason::NotSupported
                } else {
                    UnavailabilityReason::ReadFailed
                }
            }
            zbus::Error::InterfaceNotFound => UnavailabilityReason::NotSupported,
            zbus::Error::Connection(_, _) | zbus::Error::Address(_) => {
                UnavailabilityReason::NotSupported
            }
            _ => UnavailabilityReason::ReadFailed,
        }
    }

    struct IdleConnection {
        connection: Mutex<Option<BlockingConnection>>,
    }

    impl IdleConnection {
        fn new() -> Self {
            Self {
                connection: Mutex::new(None),
            }
        }

        fn idle_ms(&self) -> SensorValue<u64> {
            let mut guard = self
                .connection
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.is_none() {
                match BlockingConnection::session() {
                    Ok(connection) => *guard = Some(connection),
                    Err(error) => return SensorValue::Unavailable(dbus_reason(&error)),
                }
            }
            let Some(connection) = guard.as_ref() else {
                return SensorValue::Unavailable(UnavailabilityReason::ReadFailed);
            };
            match connection.call_method(
                Some("org.gnome.Mutter.IdleMonitor"),
                "/org/gnome/Mutter/IdleMonitor/Core",
                Some("org.gnome.Mutter.IdleMonitor"),
                "GetIdletime",
                &(),
            ) {
                Ok(reply) => match reply.body().deserialize::<u64>() {
                    Ok(millis) => SensorValue::Available(millis),
                    Err(_) => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
                },
                Err(error) => {
                    let reason = dbus_reason(&error);
                    if reason != UnavailabilityReason::ReadFailed {
                        *guard = None;
                    }
                    SensorValue::Unavailable(reason)
                }
            }
        }
    }

    /// Linux idle monitor: X11 MIT-SCREEN-SAVER on native X11 sessions, GNOME
    /// Mutter IdleMonitor D-Bus on Wayland.
    pub struct LinuxIdleMonitor {
        session_wayland: bool,
        x11_available: bool,
        gnome: IdleConnection,
    }

    impl LinuxIdleMonitor {
        pub fn new() -> Self {
            let session = crate::foreground::linux::detect_session();
            Self {
                session_wayland: session == crate::foreground::linux::SessionKind::Wayland,
                x11_available: session == crate::foreground::linux::SessionKind::X11,
                gnome: IdleConnection::new(),
            }
        }

        fn x11_idle_seconds(&self) -> SensorValue<u64> {
            let (connection, screen) = match x11rb::connect(None) {
                Ok(connection) => connection,
                Err(error) => {
                    let reason = match error {
                        x11rb::errors::ConnectError::DisplayParsingError(_) => {
                            UnavailabilityReason::NotSupported
                        }
                        _ => UnavailabilityReason::ReadFailed,
                    };
                    return SensorValue::Unavailable(reason);
                }
            };
            let Some(root) = connection
                .setup()
                .roots
                .get(screen)
                .map(|screen| screen.root)
            else {
                return SensorValue::Unavailable(UnavailabilityReason::ReadFailed);
            };
            let cookie = match connection.screensaver_query_info(root) {
                Ok(cookie) => cookie,
                Err(_) => return SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
            };
            match cookie.reply() {
                Ok(info) => SensorValue::Available(u64::from(info.ms_since_user_input) / 1_000),
                Err(x11rb::errors::ReplyError::X11Error(_)) => {
                    SensorValue::Unavailable(UnavailabilityReason::NotSupported)
                }
                Err(_) => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
            }
        }
    }

    impl Default for LinuxIdleMonitor {
        fn default() -> Self {
            Self::new()
        }
    }

    impl IdleMonitor for LinuxIdleMonitor {
        fn idle_seconds(&self) -> SensorValue<u64> {
            if self.session_wayland {
                return match self.gnome.idle_ms() {
                    SensorValue::Available(millis) => SensorValue::Available(millis / 1_000),
                    SensorValue::Unavailable(reason) => SensorValue::Unavailable(reason),
                };
            }
            if self.x11_available {
                return self.x11_idle_seconds();
            }
            SensorValue::Unavailable(UnavailabilityReason::NotSupported)
        }
    }

    struct SessionInner {
        events: Mutex<VecDeque<SessionEvent>>,
        locked: Mutex<SensorValue<bool>>,
        suspend_available: AtomicBool,
    }

    impl SessionInner {
        fn push(&self, event: SessionEvent) {
            let mut guard = self
                .events
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.len() >= 64 {
                let _ = guard.pop_front();
            }
            guard.push_back(event);
        }

        fn set_locked(&self, locked: bool) {
            let mut guard = self
                .locked
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let changed = match *guard {
                SensorValue::Available(previous) => previous != locked,
                SensorValue::Unavailable(_) => true,
            };
            *guard = SensorValue::Available(locked);
            if changed {
                self.push(if locked {
                    SessionEvent::Locked
                } else {
                    SessionEvent::Unlocked
                });
            }
        }
    }

    fn resolve_logind_session_path(connection: &BlockingConnection) -> Option<OwnedObjectPath> {
        let manager = Proxy::new(
            connection,
            "org.freedesktop.login1",
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
        )
        .ok()?;
        if let Some(session_id) = std::env::var("XDG_SESSION_ID")
            .ok()
            .filter(|id| !id.trim().is_empty())
        {
            if let Ok(path) =
                manager.call::<_, _, OwnedObjectPath>("GetSession", &(session_id.as_str(),))
            {
                return Some(path);
            }
        }
        if let Ok(path) =
            manager.call::<_, _, OwnedObjectPath>("GetSessionByPID", &(std::process::id(),))
        {
            return Some(path);
        }
        manager
            .call::<_, _, OwnedObjectPath>("GetSession", &("auto",))
            .ok()
    }

    fn query_logind_locked_hint(
        connection: &BlockingConnection,
        session_path: &OwnedObjectPath,
    ) -> SensorValue<bool> {
        let Ok(session_proxy) = Proxy::new(
            connection,
            "org.freedesktop.login1",
            session_path.as_str(),
            "org.freedesktop.login1.Session",
        ) else {
            return SensorValue::Unavailable(UnavailabilityReason::NotSupported);
        };
        match session_proxy.get_property::<bool>("LockedHint") {
            Ok(locked) => SensorValue::Available(locked),
            Err(error) => SensorValue::Unavailable(dbus_reason(&error)),
        }
    }

    /// Linux session monitor combining GNOME ScreenSaver ActiveChanged events,
    /// logind session Lock/Unlock events + `LockedHint` over D-Bus, and logind
    /// `PrepareForSleep`. Never spawns external commands (AC-SEC-06).
    pub struct LinuxSessionMonitor {
        inner: Arc<SessionInner>,
        gnome_connection: Mutex<Option<BlockingConnection>>,
        logind_session: Mutex<Option<(BlockingConnection, OwnedObjectPath)>>,
    }

    impl LinuxSessionMonitor {
        pub fn new() -> Self {
            let inner = Arc::new(SessionInner {
                events: Mutex::new(VecDeque::new()),
                locked: Mutex::new(SensorValue::Unavailable(UnavailabilityReason::NotSupported)),
                suspend_available: AtomicBool::new(false),
            });
            let logind_session = BlockingConnection::system().ok().and_then(|connection| {
                let path = resolve_logind_session_path(&connection)?;
                Some((connection, path))
            });
            let monitor = Self {
                inner: inner.clone(),
                gnome_connection: Mutex::new(BlockingConnection::session().ok()),
                logind_session: Mutex::new(logind_session),
            };
            monitor.probe_initial_lock();
            monitor.spawn_gnome_listener(inner.clone());
            monitor.spawn_logind_listeners(inner);
            monitor
        }

        fn probe_initial_lock(&self) {
            if let SensorValue::Available(active) = self.gnome_active() {
                let mut guard = self
                    .inner
                    .locked
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                if matches!(*guard, SensorValue::Unavailable(_)) {
                    *guard = SensorValue::Available(active);
                }
                return;
            }
            // Fallback for non-GNOME sessions: query `LockedHint` directly
            // over the logind D-Bus interface (no subprocesses).
            if let SensorValue::Available(locked) = self.logind_locked_hint() {
                let mut guard = self
                    .inner
                    .locked
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                *guard = SensorValue::Available(locked);
            }
        }

        fn logind_locked_hint(&self) -> SensorValue<bool> {
            let guard = self
                .logind_session
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let Some((connection, path)) = guard.as_ref() else {
                return SensorValue::Unavailable(UnavailabilityReason::NotSupported);
            };
            query_logind_locked_hint(connection, path)
        }

        fn gnome_active(&self) -> SensorValue<bool> {
            let mut guard = self
                .gnome_connection
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.is_none() {
                match BlockingConnection::session() {
                    Ok(connection) => *guard = Some(connection),
                    Err(error) => return SensorValue::Unavailable(dbus_reason(&error)),
                }
            }
            let Some(connection) = guard.as_ref() else {
                return SensorValue::Unavailable(UnavailabilityReason::ReadFailed);
            };
            match connection.call_method(
                Some("org.gnome.ScreenSaver"),
                "/org/gnome/ScreenSaver",
                Some("org.gnome.ScreenSaver"),
                "GetActive",
                &(),
            ) {
                Ok(reply) => match reply.body().deserialize::<bool>() {
                    Ok(active) => SensorValue::Available(active),
                    Err(_) => SensorValue::Unavailable(UnavailabilityReason::ReadFailed),
                },
                Err(error) => {
                    let reason = dbus_reason(&error);
                    if reason == UnavailabilityReason::NotSupported {
                        *guard = None;
                    }
                    SensorValue::Unavailable(reason)
                }
            }
        }

        fn spawn_gnome_listener(&self, inner: Arc<SessionInner>) {
            let Ok(connection) = BlockingConnection::session() else {
                return;
            };
            let spawn = std::thread::Builder::new()
                .name("blay-session-lock".to_owned())
                .spawn(move || {
                    let Ok(proxy) = Proxy::new(
                        &connection,
                        "org.gnome.ScreenSaver",
                        "/org/gnome/ScreenSaver",
                        "org.gnome.ScreenSaver",
                    ) else {
                        return;
                    };
                    let Ok(signals) = proxy.receive_signal("ActiveChanged") else {
                        return;
                    };
                    for message in signals {
                        if let Ok(active) = message.body().deserialize::<bool>() {
                            inner.set_locked(active);
                        }
                    }
                });
            if let Err(error) = spawn {
                tracing::debug!(error = %error, "could not start GNOME session listener");
            }
        }

        fn spawn_logind_listeners(&self, inner: Arc<SessionInner>) {
            let Ok(connection) = BlockingConnection::system() else {
                return;
            };
            let inner_for_sleep = inner.clone();
            let sleep_connection = connection.clone();
            let sleep_spawn = std::thread::Builder::new()
                .name("blay-session-sleep".to_owned())
                .spawn(move || {
                    let Ok(proxy) = Proxy::new(
                        &sleep_connection,
                        "org.freedesktop.login1",
                        "/org/freedesktop/login1",
                        "org.freedesktop.login1.Manager",
                    ) else {
                        return;
                    };
                    let Ok(signals) = proxy.receive_signal("PrepareForSleep") else {
                        return;
                    };
                    inner_for_sleep
                        .suspend_available
                        .store(true, Ordering::SeqCst);
                    for message in signals {
                        if let Ok(sleeping) = message.body().deserialize::<bool>() {
                            inner_for_sleep.push(if sleeping {
                                SessionEvent::Suspended
                            } else {
                                SessionEvent::Resumed
                            });
                        }
                    }
                });
            if let Err(error) = sleep_spawn {
                tracing::debug!(error = %error, "could not start logind sleep listener");
            }

            let Some(path) = resolve_logind_session_path(&connection) else {
                return;
            };
            let inner_for_lock = inner;
            let lock_spawn = std::thread::Builder::new()
                .name("blay-session-logind-lock".to_owned())
                .spawn(move || {
                    let Ok(session_proxy) = Proxy::new(
                        &connection,
                        "org.freedesktop.login1",
                        path.as_str(),
                        "org.freedesktop.login1.Session",
                    ) else {
                        return;
                    };
                    let Ok(signals) = session_proxy.receive_all_signals() else {
                        return;
                    };
                    for signal in signals {
                        let header = signal.header();
                        let Some(member) = header.member() else {
                            continue;
                        };
                        match member.as_str() {
                            "Lock" => inner_for_lock.set_locked(true),
                            "Unlock" => inner_for_lock.set_locked(false),
                            _ => {}
                        }
                    }
                });
            if let Err(error) = lock_spawn {
                tracing::debug!(error = %error, "could not start logind lock/unlock listener");
            }
        }
    }

    impl Default for LinuxSessionMonitor {
        fn default() -> Self {
            Self::new()
        }
    }

    impl SessionMonitor for LinuxSessionMonitor {
        fn drain_events(&self) -> Vec<SessionEvent> {
            let mut guard = self
                .inner
                .events
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.drain(..).collect()
        }

        fn locked(&self) -> SensorValue<bool> {
            // Query GNOME directly when available so the state is current
            // even if a signal was missed; otherwise fall back to logind's
            // `LockedHint` property over D-Bus and the cached event state.
            if let SensorValue::Available(active) = self.gnome_active() {
                let mut guard = self
                    .inner
                    .locked
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                *guard = SensorValue::Available(active);
                return SensorValue::Available(active);
            }
            if let SensorValue::Available(locked) = self.logind_locked_hint() {
                let mut guard = self
                    .inner
                    .locked
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                *guard = SensorValue::Available(locked);
                return SensorValue::Available(locked);
            }
            let guard = self
                .inner
                .locked
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            match *guard {
                SensorValue::Available(value) => SensorValue::Available(value),
                SensorValue::Unavailable(_) => {
                    SensorValue::Unavailable(UnavailabilityReason::NotSupported)
                }
            }
        }

        fn suspend_supported(&self) -> bool {
            self.inner.suspend_available.load(Ordering::SeqCst)
        }
    }

    fn extract_nested_bool(value: &Value<'_>) -> Option<bool> {
        match value {
            Value::Bool(flag) => Some(*flag),
            Value::Value(inner) => extract_nested_bool(inner),
            _ => None,
        }
    }

    /// Best-effort Do Not Disturb detection over the desktop Settings portal
    /// D-Bus interface (never spawns external commands per AC-SEC-06). If the
    /// desktop portal does not expose `show-banners`, reports `NotSupported`.
    pub struct GnomeDndMonitor {
        connection: Mutex<Option<BlockingConnection>>,
    }

    impl GnomeDndMonitor {
        pub fn new() -> Self {
            Self {
                connection: Mutex::new(None),
            }
        }
    }

    impl Default for GnomeDndMonitor {
        fn default() -> Self {
            Self::new()
        }
    }

    impl DndMonitor for GnomeDndMonitor {
        fn dnd_active(&self) -> SensorValue<bool> {
            let mut guard = self
                .connection
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.is_none() {
                match BlockingConnection::session() {
                    Ok(connection) => *guard = Some(connection),
                    Err(error) => return SensorValue::Unavailable(dbus_reason(&error)),
                }
            }
            let Some(connection) = guard.as_ref() else {
                return SensorValue::Unavailable(UnavailabilityReason::NotSupported);
            };
            match connection.call_method(
                Some("org.freedesktop.portal.Desktop"),
                "/org/freedesktop/portal/desktop",
                Some("org.freedesktop.portal.Settings"),
                "Read",
                &("org.gnome.desktop.notifications", "show-banners"),
            ) {
                Ok(reply) => match reply.body().deserialize::<OwnedValue>() {
                    Ok(value) => match extract_nested_bool(&Value::from(value)) {
                        Some(show_banners) => SensorValue::Available(!show_banners),
                        None => SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                    },
                    Err(_) => SensorValue::Unavailable(UnavailabilityReason::NotSupported),
                },
                Err(error) => {
                    let reason = dbus_reason(&error);
                    if reason != UnavailabilityReason::ReadFailed {
                        *guard = None;
                    }
                    // Portals that disallow reading notification settings
                    // return `NotFound` / `AccessDenied`; report honestly.
                    SensorValue::Unavailable(if reason == UnavailabilityReason::ReadFailed {
                        UnavailabilityReason::NotSupported
                    } else {
                        reason
                    })
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blay_core::model::sensor::SensorValue;

    #[test]
    fn platform_monitors_never_panic_and_return_values_or_reasons() {
        let monitors = platform_wellbeing_monitors();
        match monitors.idle.idle_seconds() {
            SensorValue::Available(seconds) => assert!(seconds < 365 * 24 * 3600),
            SensorValue::Unavailable(reason) => assert!(!reason.code().is_empty()),
        }
        match monitors.session.locked() {
            SensorValue::Available(_) => {}
            SensorValue::Unavailable(reason) => assert!(!reason.code().is_empty()),
        }
        let _ = monitors.session.drain_events();
        match monitors.dnd.dnd_active() {
            SensorValue::Available(_) => {}
            SensorValue::Unavailable(reason) => assert!(!reason.code().is_empty()),
        }
    }
}
