use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use hardwaremon_core::telemetry::{
    DeviceId, FiniteF64, MeasurementUnit, MetricId, MetricState, MetricValue, TelemetryReading,
    TelemetrySnapshot, Unavailability,
};

use crate::{cpu, memory};

pub(crate) type Reading<T> = Result<T, Unavailability>;

#[derive(Debug)]
pub struct LinuxCollector {
    proc_root: PathBuf,
    cpu_root: PathBuf,
    metadata: cpu::CpuMetadata,
    cpu: cpu::CpuSampler,
    buffer: String,
}

#[cfg(target_os = "linux")]
impl Default for LinuxCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl LinuxCollector {
    #[cfg(target_os = "linux")]
    pub fn new() -> Self {
        Self::with_roots("/proc".into(), "/sys/devices/system/cpu".into())
    }

    pub(crate) fn with_roots(proc_root: PathBuf, cpu_root: PathBuf) -> Self {
        let mut buffer = String::new();
        let metadata = cpu::CpuMetadata::read(read_text(&proc_root.join("cpuinfo"), &mut buffer));
        Self {
            proc_root,
            cpu_root,
            metadata,
            cpu: cpu::CpuSampler::default(),
            buffer,
        }
    }

    pub fn cpu_metadata(&self) -> &cpu::CpuMetadata {
        &self.metadata
    }

    pub fn sample(&mut self) -> TelemetrySnapshot {
        let mut sample = Sample(Vec::with_capacity(13 + 2 * self.cpu.last_core_count()));
        let meminfo = read_text(&self.proc_root.join("meminfo"), &mut self.buffer);
        memory::collect(meminfo, &mut sample);

        let uptime = read_text(&self.proc_root.join("uptime"), &mut self.buffer).and_then(|text| {
            let seconds = text
                .split_ascii_whitespace()
                .next()
                .and_then(|s| s.parse().ok());
            seconds
                .and_then(|value| Duration::try_from_secs_f64(value).ok())
                .ok_or(Unavailability::CollectionFailed)
        });
        sample.record(
            "system",
            "system.uptime",
            MeasurementUnit::Seconds,
            uptime.map(MetricValue::Seconds),
        );

        self.cpu.collect(
            &self.proc_root,
            &self.cpu_root,
            &mut self.buffer,
            &mut sample,
        );
        TelemetrySnapshot::new(SystemTime::now(), sample.0)
    }
}

pub(crate) fn read_text<'a>(path: &Path, buffer: &'a mut String) -> Reading<&'a str> {
    buffer.clear();
    File::open(path)
        .and_then(|mut file| file.read_to_string(buffer))
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => Unavailability::Unsupported,
            ErrorKind::PermissionDenied => Unavailability::PermissionDenied,
            _ => Unavailability::CollectionFailed,
        })?;
    Ok(buffer)
}

pub(crate) struct Sample(Vec<TelemetryReading>);

impl Sample {
    pub(crate) fn record(
        &mut self,
        device: &str,
        key: &str,
        unit: MeasurementUnit,
        value: Reading<MetricValue>,
    ) {
        self.0.push(TelemetryReading {
            device_id: DeviceId::new(device).expect("Linux telemetry device ID is nonempty"),
            metric_id: MetricId::new(key).expect("Linux telemetry metric ID is nonempty"),
            observed_at: SystemTime::now(),
            state: match value {
                Ok(value) => MetricState::Available(value),
                Err(reason) => MetricState::Unavailable { unit, reason },
            },
        });
    }
}

pub(crate) fn percentage(numerator: u64, denominator: u64) -> Reading<MetricValue> {
    FiniteF64::new(100.0 * numerator as f64 / denominator as f64)
        .map(MetricValue::Percent)
        .ok_or(Unavailability::CollectionFailed)
}
