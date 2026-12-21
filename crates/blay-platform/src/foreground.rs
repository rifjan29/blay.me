//! Foreground fullscreen detection used by the widget's Auto-hide mode
//! (ADR-0006). Only X11 EWMH sessions on Linux expose a dependable signal
//! without extra portals; Wayland and non-Linux sessions report an explicit
//! `Unavailable` reason so the shell can fall back to a persistent display
//! mode and document the limitation.

use std::sync::Arc;

use blay_core::ports::ForegroundMonitor;

/// Returns the monitor for the current OS/session.
pub fn platform_foreground_monitor() -> Arc<dyn ForegroundMonitor> {
    #[cfg(target_os = "linux")]
    {
        Arc::new(linux::X11ForegroundMonitor::for_current_session())
    }
    #[cfg(not(target_os = "linux"))]
    {
        Arc::new(UnsupportedForegroundMonitor)
    }
}

/// Fallback for platforms where fullscreen detection is not implemented yet.
#[cfg(any(not(target_os = "linux"), test))]
pub struct UnsupportedForegroundMonitor;

#[cfg(any(not(target_os = "linux"), test))]
impl ForegroundMonitor for UnsupportedForegroundMonitor {
    fn fullscreen_active(&self) -> blay_core::model::sensor::SensorValue<bool> {
        blay_core::model::sensor::SensorValue::Unavailable(
            blay_core::model::sensor::UnavailabilityReason::NotImplementedOnOs,
        )
    }
}

#[cfg(target_os = "linux")]
pub mod linux {
    use std::env;
    use std::sync::Mutex;

    use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
    use blay_core::ports::ForegroundMonitor;
    use x11rb::connection::Connection;
    use x11rb::errors::{ConnectError, ReplyError};
    use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt, Window};
    use x11rb::rust_connection::RustConnection;

    /// How the current Linux session can be queried.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SessionKind {
        Wayland,
        X11,
        NoDisplay,
    }

    /// Classifies the session from environment variables. Wayland sessions
    /// report `Wayland` even when XWayland sets `DISPLAY`, because native
    /// Wayland windows are invisible to X11 EWMH queries.
    pub fn detect_session() -> SessionKind {
        let session_type = env::var("XDG_SESSION_TYPE").unwrap_or_default();
        let session = session_type.trim().to_ascii_lowercase();
        let wayland_display = env::var("WAYLAND_DISPLAY")
            .map(|v| !v.is_empty())
            .unwrap_or(false);
        if session == "wayland" || (wayland_display && session != "x11") {
            return SessionKind::Wayland;
        }
        match env::var("DISPLAY") {
            Ok(display) if !display.trim().is_empty() => SessionKind::X11,
            _ => SessionKind::NoDisplay,
        }
    }

    /// Probes whether the current Linux session has an active compositing
    /// manager capable of window transparency (ADR-0006, AC-WIDGET-11).
    /// Wayland is always composited; X11 queries `_NET_WM_CM_S<screen>`.
    pub fn compositor_active() -> bool {
        match detect_session() {
            SessionKind::Wayland => true,
            SessionKind::NoDisplay => false,
            SessionKind::X11 => x11_compositor_active(),
        }
    }

    fn x11_compositor_active() -> bool {
        let Ok((connection, screen)) = RustConnection::connect(None) else {
            return false;
        };
        let atom_name = format!("_NET_WM_CM_S{screen}");
        let Ok(atom_cookie) = connection.intern_atom(true, atom_name.as_bytes()) else {
            return false;
        };
        let Ok(atom_reply) = atom_cookie.reply() else {
            return false;
        };
        if atom_reply.atom == 0 {
            return false;
        }
        let Ok(owner_cookie) = connection.get_selection_owner(atom_reply.atom) else {
            return false;
        };
        owner_cookie
            .reply()
            .map(|reply| reply.owner != 0)
            .unwrap_or(false)
    }

    struct X11State {
        connection: RustConnection,
        root: Window,
        active_window_atom: Atom,
        wm_state_atom: Atom,
        fullscreen_atom: Atom,
        wm_check_atom: Atom,
    }

    enum Probe {
        Active(bool),
        Disconnected,
        Failed(UnavailabilityReason),
    }

    impl X11State {
        fn connect() -> Result<Self, UnavailabilityReason> {
            let (connection, screen) =
                RustConnection::connect(None).map_err(|error| match error {
                    ConnectError::DisplayParsingError(_) => UnavailabilityReason::NotSupported,
                    _ => UnavailabilityReason::ReadFailed,
                })?;
            let root = connection
                .setup()
                .roots
                .get(screen)
                .map(|screen| screen.root)
                .ok_or(UnavailabilityReason::ReadFailed)?;
            let atom = |name: &[u8]| -> Result<Atom, UnavailabilityReason> {
                connection
                    .intern_atom(false, name)
                    .map_err(|_| UnavailabilityReason::ReadFailed)?
                    .reply()
                    .map(|reply| reply.atom)
                    .map_err(|_| UnavailabilityReason::ReadFailed)
            };
            Ok(Self {
                active_window_atom: atom(b"_NET_ACTIVE_WINDOW")?,
                wm_state_atom: atom(b"_NET_WM_STATE")?,
                fullscreen_atom: atom(b"_NET_WM_STATE_FULLSCREEN")?,
                wm_check_atom: atom(b"_NET_SUPPORTING_WM_CHECK")?,
                root,
                connection,
            })
        }

        fn fullscreen_active(&self) -> Probe {
            // EWMH requires a supporting WM to advertise itself. Without it
            // the property queries below would always report "not fullscreen".
            let check = match self.connection.get_property(
                false,
                self.root,
                self.wm_check_atom,
                AtomEnum::WINDOW,
                0,
                1,
            ) {
                Ok(cookie) => cookie.reply(),
                Err(_) => return Probe::Disconnected,
            };
            match check {
                Ok(reply) if reply.format == 0 || reply.value_len == 0 => {
                    return Probe::Failed(UnavailabilityReason::NotSupported);
                }
                Ok(_) => {}
                Err(ReplyError::ConnectionError(_)) => return Probe::Disconnected,
                Err(ReplyError::X11Error(_)) => {
                    return Probe::Failed(UnavailabilityReason::NotSupported);
                }
            }

            let active = match self.connection.get_property(
                false,
                self.root,
                self.active_window_atom,
                AtomEnum::WINDOW,
                0,
                1,
            ) {
                Ok(cookie) => cookie.reply(),
                Err(_) => return Probe::Disconnected,
            };
            let active_window: Window = match active {
                Ok(reply) => match reply.value32().and_then(|mut values| values.next()) {
                    Some(window) => window,
                    None => return Probe::Active(false),
                },
                Err(ReplyError::ConnectionError(_)) => return Probe::Disconnected,
                Err(ReplyError::X11Error(_)) => {
                    return Probe::Failed(UnavailabilityReason::ReadFailed);
                }
            };
            if active_window == 0 || active_window == self.root {
                return Probe::Active(false);
            }

            let states = match self.connection.get_property(
                false,
                active_window,
                self.wm_state_atom,
                AtomEnum::ATOM,
                0,
                1024,
            ) {
                Ok(cookie) => cookie.reply(),
                Err(_) => return Probe::Disconnected,
            };
            match states {
                Ok(reply) => {
                    let fullscreen = reply
                        .value32()
                        .map(|mut values| values.any(|atom| atom == self.fullscreen_atom))
                        .unwrap_or(false);
                    Probe::Active(fullscreen)
                }
                // The active window can disappear between the two queries.
                Err(ReplyError::X11Error(_)) => Probe::Active(false),
                Err(ReplyError::ConnectionError(_)) => Probe::Disconnected,
            }
        }
    }

    pub struct X11ForegroundMonitor {
        session: SessionKind,
        state: Mutex<Option<X11State>>,
    }

    impl X11ForegroundMonitor {
        pub fn for_current_session() -> Self {
            Self {
                session: detect_session(),
                state: Mutex::new(None),
            }
        }
    }

    impl ForegroundMonitor for X11ForegroundMonitor {
        fn fullscreen_active(&self) -> SensorValue<bool> {
            match self.session {
                SessionKind::Wayland | SessionKind::NoDisplay => {
                    return SensorValue::Unavailable(UnavailabilityReason::NotSupported);
                }
                SessionKind::X11 => {}
            }
            let mut guard = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.is_none() {
                match X11State::connect() {
                    Ok(state) => *guard = Some(state),
                    Err(reason) => return SensorValue::Unavailable(reason),
                }
            }
            let probe = guard
                .as_ref()
                .map(X11State::fullscreen_active)
                .unwrap_or(Probe::Disconnected);
            match probe {
                Probe::Active(value) => SensorValue::Available(value),
                Probe::Failed(reason) => SensorValue::Unavailable(reason),
                Probe::Disconnected => {
                    *guard = None;
                    SensorValue::Unavailable(UnavailabilityReason::ReadFailed)
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn only_wayland_x11_and_headless_are_recognized() {
            assert!(matches!(
                detect_session(),
                SessionKind::Wayland | SessionKind::X11 | SessionKind::NoDisplay
            ));
        }
    }
}
