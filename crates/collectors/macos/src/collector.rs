use std::time::SystemTime;

use hardwaremon_core::telemetry::{
    DeviceId, MeasurementUnit, MetricId, MetricState, MetricValue, TelemetryReading,
    TelemetrySnapshot,
};

use crate::cpu::{Reading, Sampler};
use crate::native;

#[derive(Debug)]
pub struct CpuMetadata {
    model: Reading<Box<str>>,
    vendor: Reading<Box<str>>,
}

impl CpuMetadata {
    pub fn model(&self) -> Reading<&str> {
        self.model.as_deref().map_err(|&reason| reason)
    }

    pub fn vendor(&self) -> Reading<&str> {
        self.vendor.as_deref().map_err(|&reason| reason)
    }

    pub fn architecture(&self) -> &'static str {
        std::env::consts::ARCH
    }
}

#[derive(Debug)]
pub struct MacosCollector {
    metadata: CpuMetadata,
    sampler: Sampler,
}

impl Default for MacosCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl MacosCollector {
    pub fn new() -> Self {
        Self {
            metadata: CpuMetadata {
                model: native::text(c"machdep.cpu.brand_string"),
                vendor: native::text(c"machdep.cpu.vendor"),
            },
            sampler: Sampler::default(),
        }
    }

    pub fn cpu_metadata(&self) -> &CpuMetadata {
        &self.metadata
    }

    pub fn sample(&mut self) -> TelemetrySnapshot {
        let readings = [
            reading(
                "cpu.physical_cores",
                MeasurementUnit::Count,
                native::count(c"hw.physicalcpu").map(MetricValue::Count),
            ),
            reading(
                "cpu.logical_cores",
                MeasurementUnit::Count,
                native::count(c"hw.logicalcpu").map(MetricValue::Count),
            ),
            reading(
                "cpu.utilisation",
                MeasurementUnit::Percent,
                self.sampler.utilisation(native::ticks()),
            ),
        ];
        TelemetrySnapshot::new(SystemTime::now(), readings)
    }
}

fn reading(key: &str, unit: MeasurementUnit, value: Reading<MetricValue>) -> TelemetryReading {
    TelemetryReading {
        device_id: DeviceId::new("cpu").expect("nonempty device ID"),
        metric_id: MetricId::new(key).expect("nonempty metric ID"),
        observed_at: SystemTime::now(),
        state: match value {
            Ok(value) => MetricState::Available(value),
            Err(reason) => MetricState::Unavailable { unit, reason },
        },
    }
}
