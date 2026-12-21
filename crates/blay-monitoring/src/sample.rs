//! Typed samples produced by one sensor group read.

use blay_core::model::sensor::{SensorValue, UnavailabilityReason};
use blay_core::model::telemetry::{
    BatteryReading, CpuReading, GpuReading, MemoryReading, NetworkReading, ProcessInfo,
    StorageReading, SystemInfo, ThermalReading,
};

use crate::plan::SensorGroup;

#[derive(Debug, Clone, PartialEq)]
pub enum GroupSample {
    CpuRam {
        cpu: CpuReading,
        memory: MemoryReading,
    },
    Network(NetworkReading),
    Thermal(ThermalReading),
    Gpu(GpuReading),
    Battery(BatteryReading),
    Storage(StorageReading),
    System(SystemInfo),
    Processes(SensorValue<Vec<ProcessInfo>>),
}

impl GroupSample {
    pub fn group(&self) -> SensorGroup {
        match self {
            Self::CpuRam { .. } => SensorGroup::CpuRam,
            Self::Network(_) => SensorGroup::Network,
            Self::Thermal(_) => SensorGroup::Thermal,
            Self::Gpu(_) => SensorGroup::Gpu,
            Self::Battery(_) => SensorGroup::Battery,
            Self::Storage(_) => SensorGroup::Storage,
            Self::System(_) => SensorGroup::System,
            Self::Processes(_) => SensorGroup::Processes,
        }
    }

    /// Builds an explicitly unavailable sample for a group whose read failed
    /// or panicked. No field ever defaults to zero.
    pub fn unavailable(group: SensorGroup, reason: UnavailabilityReason) -> Self {
        match group {
            SensorGroup::CpuRam => Self::CpuRam {
                cpu: CpuReading::all_unavailable(reason),
                memory: MemoryReading::all_unavailable(reason),
            },
            SensorGroup::Network => Self::Network(NetworkReading::all_unavailable(reason)),
            SensorGroup::Thermal => Self::Thermal(ThermalReading::all_unavailable(reason)),
            SensorGroup::Gpu => Self::Gpu(GpuReading::all_unavailable(reason)),
            SensorGroup::Battery => Self::Battery(BatteryReading::all_unavailable(reason)),
            SensorGroup::Storage => Self::Storage(StorageReading::all_unavailable(reason)),
            SensorGroup::System => Self::System(SystemInfo::unknown(reason)),
            SensorGroup::Processes => Self::Processes(SensorValue::Unavailable(reason)),
        }
    }
}
