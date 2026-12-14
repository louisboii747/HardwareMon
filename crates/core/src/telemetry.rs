use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(Box<str>);

impl DeviceId {
    pub fn new(key: impl Into<Box<str>>) -> Option<Self> {
        let key = key.into();
        if key.trim().is_empty() {
            return None;
        }
        Some(Self(key))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MetricId(Box<str>);

impl MetricId {
    pub fn new(key: impl Into<Box<str>>) -> Option<Self> {
        let key = key.into();
        if key.trim().is_empty() {
            return None;
        }
        Some(Self(key))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FiniteF64(f64);

impl FiniteF64 {
    pub fn new(value: f64) -> Option<Self> {
        if !value.is_finite() {
            return None;
        }
        Some(Self(value))
    }

    pub fn get(self) -> f64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasurementUnit {
    Count,
    Bytes,
    BytesPerSecond,
    Hertz,
    Percent,
    Celsius,
    Watts,
    Volts,
    RevolutionsPerMinute,
    Seconds,
    Boolean,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricValue {
    Count(u64),
    Bytes(u64),
    BytesPerSecond(FiniteF64),
    Hertz(FiniteF64),
    Percent(FiniteF64),
    Celsius(FiniteF64),
    Watts(FiniteF64),
    Volts(FiniteF64),
    RevolutionsPerMinute(FiniteF64),
    Seconds(Duration),
    Boolean(bool),
}

impl MetricValue {
    pub fn unit(self) -> MeasurementUnit {
        match self {
            Self::Count(_) => MeasurementUnit::Count,
            Self::Bytes(_) => MeasurementUnit::Bytes,
            Self::BytesPerSecond(_) => MeasurementUnit::BytesPerSecond,
            Self::Hertz(_) => MeasurementUnit::Hertz,
            Self::Percent(_) => MeasurementUnit::Percent,
            Self::Celsius(_) => MeasurementUnit::Celsius,
            Self::Watts(_) => MeasurementUnit::Watts,
            Self::Volts(_) => MeasurementUnit::Volts,
            Self::RevolutionsPerMinute(_) => MeasurementUnit::RevolutionsPerMinute,
            Self::Seconds(_) => MeasurementUnit::Seconds,
            Self::Boolean(_) => MeasurementUnit::Boolean,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailability {
    Unsupported,
    PermissionDenied,
    Stale,
    CollectionFailed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricState {
    Available(MetricValue),
    Unavailable {
        unit: MeasurementUnit,
        reason: Unavailability,
    },
}

impl MetricState {
    pub fn unit(self) -> MeasurementUnit {
        match self {
            Self::Available(value) => value.unit(),
            Self::Unavailable { unit, .. } => unit,
        }
    }

    pub fn value(self) -> Option<MetricValue> {
        match self {
            Self::Available(value) => Some(value),
            Self::Unavailable { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TelemetryReading {
    pub device_id: DeviceId,
    pub metric_id: MetricId,
    pub observed_at: SystemTime,
    pub state: MetricState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TelemetrySnapshot {
    captured_at: SystemTime,
    readings: Box<[TelemetryReading]>,
}

impl TelemetrySnapshot {
    pub fn new(captured_at: SystemTime, readings: impl Into<Box<[TelemetryReading]>>) -> Self {
        Self {
            captured_at,
            readings: readings.into(),
        }
    }

    pub fn captured_at(&self) -> SystemTime {
        self.captured_at
    }

    pub fn readings(&self) -> &[TelemetryReading] {
        &self.readings
    }
}

#[cfg(test)]
mod tests;
