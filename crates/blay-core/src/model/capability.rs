use serde::{Deserialize, Serialize};

use super::sensor::UnavailabilityReason;

/// Stable identifiers for optional sensors and OS integrations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityId {
    CpuUsage,
    Memory,
    Swap,
    CpuFrequency,
    Gpu,
    Thermal,
    Fan,
    Storage,
    Battery,
    BatteryHealth,
    Network,
    Processes,
    Uptime,
    IdleDetection,
    LockDetection,
    SuspendDetection,
    ForegroundFullscreen,
    Dnd,
    /// OS integrations reported by the desktop shell (src-tauri).
    Notifications,
    Autostart,
    Tray,
    Transparency,
    WindowPositioning,
}

/// Availability of one optional capability on the current platform/session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub id: CapabilityId,
    pub available: bool,
    pub reason: Option<UnavailabilityReason>,
}

impl Capability {
    pub const fn available(id: CapabilityId) -> Self {
        Self {
            id,
            available: true,
            reason: None,
        }
    }

    pub const fn unavailable(id: CapabilityId, reason: UnavailabilityReason) -> Self {
        Self {
            id,
            available: false,
            reason: Some(reason),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_capability_carries_a_reason() {
        let capability = Capability::unavailable(
            CapabilityId::Thermal,
            UnavailabilityReason::PermissionDenied,
        );
        assert!(!capability.available);
        assert_eq!(
            capability.reason,
            Some(UnavailabilityReason::PermissionDenied)
        );
        let json = serde_json::to_value(&capability).unwrap();
        assert_eq!(json["id"], "thermal");
        assert_eq!(json["reason"], "permission_denied");
    }

    #[test]
    fn available_capability_has_no_reason() {
        let capability = Capability::available(CapabilityId::CpuUsage);
        assert!(capability.available);
        assert_eq!(capability.reason, None);
    }
}
