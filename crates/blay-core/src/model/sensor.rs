use serde::{Deserialize, Serialize};

/// Why a sensor or OS integration cannot provide a value.
///
/// The UI renders an unavailable sensor as `N/A` with this reason. It must
/// never be converted into a zero or an estimated value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnavailabilityReason {
    NoHardware,
    NotSupported,
    PermissionDenied,
    ReadFailed,
    NotImplementedOnOs,
    Unknown,
}

impl UnavailabilityReason {
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoHardware => "no_hardware",
            Self::NotSupported => "not_supported",
            Self::PermissionDenied => "permission_denied",
            Self::ReadFailed => "read_failed",
            Self::NotImplementedOnOs => "not_implemented_on_os",
            Self::Unknown => "unknown",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::NoHardware => "No compatible hardware was detected.",
            Self::NotSupported => "This platform or session does not expose the sensor.",
            Self::PermissionDenied => "The operating system denied access to the sensor.",
            Self::ReadFailed => "The sensor could not be read at this time.",
            Self::NotImplementedOnOs => "Not implemented for this operating system yet.",
            Self::Unknown => "The sensor is unavailable for an unknown reason.",
        }
    }
}

/// A value that is either genuinely measured or explicitly unavailable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", content = "value", rename_all = "snake_case")]
pub enum SensorValue<T> {
    Available(T),
    Unavailable(UnavailabilityReason),
}

impl<T> SensorValue<T> {
    pub const fn is_available(&self) -> bool {
        matches!(self, Self::Available(_))
    }

    pub const fn reason(&self) -> Option<UnavailabilityReason> {
        match self {
            Self::Available(_) => None,
            Self::Unavailable(reason) => Some(*reason),
        }
    }

    pub fn as_ref(&self) -> SensorValue<&T> {
        match self {
            Self::Available(value) => SensorValue::Available(value),
            Self::Unavailable(reason) => SensorValue::Unavailable(*reason),
        }
    }

    pub fn map<U>(self, map: impl FnOnce(T) -> U) -> SensorValue<U> {
        match self {
            Self::Available(value) => SensorValue::Available(map(value)),
            Self::Unavailable(reason) => SensorValue::Unavailable(reason),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_available_and_unavailable_without_faking_zero() {
        let available = SensorValue::Available(42.5_f64);
        assert_eq!(
            serde_json::to_value(&available).unwrap(),
            serde_json::json!({ "status": "available", "value": 42.5 })
        );

        let unavailable: SensorValue<f64> =
            SensorValue::Unavailable(UnavailabilityReason::NoHardware);
        assert_eq!(
            serde_json::to_value(&unavailable).unwrap(),
            serde_json::json!({ "status": "unavailable", "value": "no_hardware" })
        );
        assert!(!unavailable.is_available());
        assert_eq!(unavailable.reason(), Some(UnavailabilityReason::NoHardware));
    }

    #[test]
    fn maps_only_available_values() {
        let available = SensorValue::Available(21_u32).map(|value| value * 2);
        assert_eq!(available, SensorValue::Available(42));
        let unavailable: SensorValue<u32> =
            SensorValue::Unavailable(UnavailabilityReason::PermissionDenied);
        assert_eq!(
            unavailable.map(|value| value * 2),
            SensorValue::Unavailable(UnavailabilityReason::PermissionDenied)
        );
    }
}
