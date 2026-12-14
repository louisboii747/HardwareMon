use hardwaremon_core::telemetry::{MeasurementUnit, MetricValue, Unavailability};

use crate::collector::{Reading, Sample, percentage};

pub(crate) fn collect(contents: Reading<&str>, sample: &mut Sample) {
    let mut fields = [
        ("MemTotal", "memory.total", Err(Unavailability::Unsupported)),
        (
            "MemAvailable",
            "memory.available",
            Err(Unavailability::Unsupported),
        ),
        ("Cached", "memory.cached", Err(Unavailability::Unsupported)),
        (
            "Buffers",
            "memory.buffers",
            Err(Unavailability::Unsupported),
        ),
        ("SwapTotal", "swap.total", Err(Unavailability::Unsupported)),
        ("SwapFree", "swap.free", Err(Unavailability::Unsupported)),
    ];
    match contents {
        Ok(text) => {
            for (field, value) in text.lines().filter_map(|line| line.split_once(':')) {
                if let Some((_, _, bytes)) = fields.iter_mut().find(|(name, _, _)| *name == field) {
                    *bytes = parse_bytes(value);
                }
            }
        }
        Err(reason) => {
            for (_, _, bytes) in &mut fields {
                *bytes = Err(reason);
            }
        }
    }

    let [
        (_, _, total),
        (_, _, available),
        _,
        _,
        (_, _, swap_total),
        (_, _, swap_free),
    ] = &mut fields;
    *total = total.and_then(|total| {
        if total == 0 {
            Err(Unavailability::CollectionFailed)
        } else {
            Ok(total)
        }
    });
    *available = valid_free(*total, *available);
    *swap_free = valid_free(*swap_total, *swap_free);
    let (total, available, swap_total, swap_free) = (*total, *available, *swap_total, *swap_free);

    for (_, key, bytes) in fields {
        sample.record(
            "memory",
            key,
            MeasurementUnit::Bytes,
            bytes.map(MetricValue::Bytes),
        );
    }
    let used = subtract(total, available);
    sample.record(
        "memory",
        "memory.used",
        MeasurementUnit::Bytes,
        used.map(MetricValue::Bytes),
    );
    sample.record(
        "memory",
        "memory.utilisation",
        MeasurementUnit::Percent,
        used.and_then(|used| percentage(used, total?)),
    );
    sample.record(
        "memory",
        "swap.used",
        MeasurementUnit::Bytes,
        subtract(swap_total, swap_free).map(MetricValue::Bytes),
    );
}

fn parse_bytes(value: &str) -> Reading<u64> {
    let mut fields = value.split_ascii_whitespace();
    let amount = fields.next().and_then(|amount| amount.parse::<u64>().ok());
    if fields.next() != Some("kB") || fields.next().is_some() {
        return Err(Unavailability::CollectionFailed);
    }
    amount
        .and_then(|amount| amount.checked_mul(1024))
        .ok_or(Unavailability::CollectionFailed)
}

fn valid_free(total: Reading<u64>, free: Reading<u64>) -> Reading<u64> {
    match (total, free) {
        (Ok(total), Ok(free)) if free > total => Err(Unavailability::CollectionFailed),
        _ => free,
    }
}

fn subtract(total: Reading<u64>, free: Reading<u64>) -> Reading<u64> {
    total?
        .checked_sub(free?)
        .ok_or(Unavailability::CollectionFailed)
}
