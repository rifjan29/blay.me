use crate::model::capability::Capability;
use crate::model::sensor::SensorValue;
use crate::model::telemetry::{
    BatteryReading, CpuReading, GpuReading, MemoryReading, NetworkReading, ProcessInfo,
    StorageReading, SystemInfo, ThermalReading,
};

/// Contract implemented by `LinuxProvider`, `WindowsProvider`, and
/// `MacOSProvider` in `blay-platform` (ADR-0004).
///
/// Every optional sensor is wrapped in `SensorValue`; adapters must return
/// `Unavailable(reason)` instead of zero, estimates, or placeholders when a
/// sensor cannot be read. Methods are blocking and are called from worker
/// threads, never from the UI thread.
pub trait SystemProvider: Send + Sync {
    /// Availability of optional sensors/features on this machine and session.
    fn probe_capabilities(&self) -> Vec<Capability>;

    fn cpu(&self) -> CpuReading;
    fn memory(&self) -> MemoryReading;
    fn network(&self) -> NetworkReading;
    fn storage(&self) -> StorageReading;
    fn battery(&self) -> BatteryReading;
    fn thermal(&self) -> ThermalReading;
    fn gpu(&self) -> GpuReading;
    /// Top processes sorted by CPU then memory. Only names are collected;
    /// command lines must never be exposed.
    fn processes(&self, limit: usize) -> SensorValue<Vec<ProcessInfo>>;
    fn system_info(&self) -> SystemInfo;
}

/// Detects whether a foreground application is fullscreen (used for the
/// widget's Auto-hide mode). Returns `Unavailable` when the session/compositor
/// cannot expose this honestly (for example, Wayland without a portal API).
pub trait ForegroundMonitor: Send + Sync {
    fn fullscreen_active(&self) -> SensorValue<bool>;
}
