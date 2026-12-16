use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use hardwaremon_core::telemetry::{
    MeasurementUnit, MetricState, MetricValue, TelemetryReading, TelemetrySnapshot, Unavailability,
};
use serde::{Serialize, Serializer};

#[derive(Clone, Copy)]
pub(super) struct Cpu<'a> {
    pub model: Result<&'a str, Unavailability>,
    pub vendor: Result<&'a str, Unavailability>,
    pub architecture: &'a str,
}

fn reason(error: Unavailability) -> &'static str {
    match error {
        Unavailability::Unsupported => "unsupported",
        Unavailability::PermissionDenied => "permission_denied",
        Unavailability::Stale => "stale",
        Unavailability::CollectionFailed => "collection_failed",
    }
}

fn unit(unit: MeasurementUnit) -> &'static str {
    match unit {
        MeasurementUnit::Count => "count",
        MeasurementUnit::Bytes => "B",
        MeasurementUnit::BytesPerSecond => "B/s",
        MeasurementUnit::Hertz => "Hz",
        MeasurementUnit::Percent => "%",
        MeasurementUnit::Celsius => "°C",
        MeasurementUnit::Watts => "W",
        MeasurementUnit::Volts => "V",
        MeasurementUnit::RevolutionsPerMinute => "rpm",
        MeasurementUnit::Seconds => "s",
        MeasurementUnit::Boolean => "boolean",
    }
}

fn millis(time: SystemTime) -> i128 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_millis() as i128,
        Err(e) => -(e.duration().as_millis() as i128),
    }
}

fn label(id: &str) -> &str {
    match id {
        "cpu.utilisation" | "memory.utilisation" => "Utilisation",
        "cpu.frequency" => "Frequency",
        "cpu.logical_cores" => "Logical cores",
        "cpu.physical_cores" => "Physical cores",
        "system.uptime" => "Uptime",
        "memory.total" => "Total RAM",
        "memory.available" => "Available RAM",
        "memory.used" => "Used RAM",
        "memory.cached" => "Cached",
        "memory.buffers" => "Buffers",
        "swap.total" => "Total swap",
        "swap.free" => "Free swap",
        "swap.used" => "Used swap",
        other => other,
    }
}

fn human_reason(error: Unavailability) -> &'static str {
    match error {
        Unavailability::PermissionDenied => "permission denied",
        Unavailability::CollectionFailed => "collection failed",
        other => reason(other),
    }
}

pub(super) fn human(
    out: &mut impl Write,
    cpu: Cpu<'_>,
    snapshot: &TelemetrySnapshot,
) -> io::Result<()> {
    writeln!(
        out,
        "HardwareMon   {} ms since Unix epoch",
        millis(snapshot.captured_at())
    )?;
    writeln!(
        out,
        "CPU model     {}",
        cpu.model.unwrap_or_else(|e| human_reason(e))
    )?;
    writeln!(
        out,
        "CPU vendor    {}",
        cpu.vendor.unwrap_or_else(|e| human_reason(e))
    )?;
    writeln!(out, "Architecture  {}", cpu.architecture)?;
    for reading in snapshot.readings() {
        write!(
            out,
            "{:<12}  {:<18}  ",
            reading.device_id.as_str(),
            label(reading.metric_id.as_str())
        )?;
        match reading.state {
            MetricState::Unavailable { reason, .. } => writeln!(out, "{}", human_reason(reason))?,
            MetricState::Available(value) => human_value(out, value)?,
        }
    }
    writeln!(out)
}

fn human_value(out: &mut impl Write, value: MetricValue) -> io::Result<()> {
    use MetricValue::*;
    match value {
        Count(n) => writeln!(out, "{n}"),
        Boolean(b) => writeln!(out, "{b}"),
        Bytes(n) if n < 1024 => writeln!(out, "{n} B"),
        Bytes(n) => {
            let mut size = n as f64;
            let mut suffix = "B";
            for next in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
                if size < 1024.0 {
                    break;
                }
                size /= 1024.0;
                suffix = next;
            }
            writeln!(out, "{size:.2} {suffix}")
        }
        Percent(n) => writeln!(out, "{:.2}%", n.get()),
        Hertz(n) => writeln!(out, "{:.3} MHz", n.get() / 1e6),
        Seconds(d) => writeln!(out, "{:.2} s", d.as_secs_f64()),
        BytesPerSecond(n) | Celsius(n) | Watts(n) | Volts(n) | RevolutionsPerMinute(n) => {
            writeln!(out, "{:.2} {}", n.get(), unit(value.unit()))
        }
    }
}

#[derive(Serialize)]
struct Field<T> {
    status: &'static str,
    value: Option<T>,
}

impl<T> From<Result<T, Unavailability>> for Field<T> {
    fn from(result: Result<T, Unavailability>) -> Self {
        match result {
            Ok(value) => Self {
                status: "available",
                value: Some(value),
            },
            Err(error) => Self {
                status: reason(error),
                value: None,
            },
        }
    }
}

struct Raw(MetricValue);

impl Serialize for Raw {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use MetricValue::*;
        match self.0 {
            Count(n) | Bytes(n) => serializer.serialize_u64(n),
            Boolean(b) => serializer.serialize_bool(b),
            Seconds(d) => serializer.serialize_f64(d.as_secs_f64()),
            BytesPerSecond(n)
            | Hertz(n)
            | Percent(n)
            | Celsius(n)
            | Watts(n)
            | Volts(n)
            | RevolutionsPerMinute(n) => serializer.serialize_f64(n.get()),
        }
    }
}

#[derive(Serialize)]
struct Reading<'a> {
    device_id: &'a str,
    metric_id: &'a str,
    observed_at_ms: i128,
    unit: &'static str,
    #[serde(flatten)]
    field: Field<Raw>,
}

fn readings<S: Serializer>(items: &[TelemetryReading], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(items.iter().map(|item| {
        Reading {
            device_id: item.device_id.as_str(),
            metric_id: item.metric_id.as_str(),
            observed_at_ms: millis(item.observed_at),
            unit: unit(item.state.unit()),
            field: match item.state {
                MetricState::Available(value) => Ok(Raw(value)),
                MetricState::Unavailable { reason, .. } => Err(reason),
            }
            .into(),
        }
    }))
}

#[derive(Serialize)]
struct Record<'a> {
    captured_at_ms: i128,
    cpu_model: Field<&'a str>,
    cpu_vendor: Field<&'a str>,
    architecture: &'a str,
    #[serde(serialize_with = "readings")]
    readings: &'a [TelemetryReading],
}

pub(super) fn json(
    out: &mut impl Write,
    cpu: Cpu<'_>,
    snapshot: &TelemetrySnapshot,
) -> io::Result<()> {
    let record = Record {
        captured_at_ms: millis(snapshot.captured_at()),
        cpu_model: cpu.model.into(),
        cpu_vendor: cpu.vendor.into(),
        architecture: cpu.architecture,
        readings: snapshot.readings(),
    };
    serde_json::to_writer(&mut *out, &record).map_err(io::Error::from)?;
    writeln!(out)
}
