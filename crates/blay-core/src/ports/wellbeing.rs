use crate::model::sensor::SensorValue;

/// Reports how long the current user session has been idle, using the native
/// OS idle API only (no input hooks, ADR-0008). Unsupported sessions must
/// return `Unavailable`, never an estimate.
pub trait IdleMonitor: Send + Sync {
    fn idle_seconds(&self) -> SensorValue<u64>;
}

/// A lock/unlock or suspend/resume event observed from the OS session layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEvent {
    Locked,
    Unlocked,
    Suspended,
    Resumed,
}

/// OS session monitor for lock/unlock and suspend/resume. Implementations
/// deliver events into an internal buffer drained by the wellbeing engine.
pub trait SessionMonitor: Send + Sync {
    /// Drains events observed since the last call.
    fn drain_events(&self) -> Vec<SessionEvent>;

    /// Current lock state when the platform can report it reliably.
    fn locked(&self) -> SensorValue<bool>;

    /// Whether suspend/resume notifications are wired for this session.
    fn suspend_supported(&self) -> bool {
        self.locked().is_available()
    }
}

/// Optional Do Not Disturb / Focus detection (WELL-11, best-effort).
pub trait DndMonitor: Send + Sync {
    fn dnd_active(&self) -> SensorValue<bool>;
}

/// Collection of the wellbeing monitors for the current OS/session.
#[derive(Clone)]
pub struct WellbeingMonitors {
    pub idle: std::sync::Arc<dyn IdleMonitor>,
    pub session: std::sync::Arc<dyn SessionMonitor>,
    pub dnd: std::sync::Arc<dyn DndMonitor>,
}
