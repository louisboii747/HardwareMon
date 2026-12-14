use std::collections::HashSet;
use std::time::UNIX_EPOCH;

use super::*;

#[test]
fn identifiers_reject_blank_keys() {
    for key in ["", " \t\n", "\u{2003}"] {
        assert_eq!(DeviceId::new(key), None);
        assert_eq!(MetricId::new(key), None);
    }
}

#[test]
fn identifiers_preserve_opaque_keys() {
    let device_key = "inventory/PCI/0000:00:02.0";
    let metric_key = "gpu.temperature.core";
    let device = DeviceId::new(device_key).unwrap();
    let metric = MetricId::new(metric_key).unwrap();

    assert_eq!(device.as_str(), device_key);
    assert_eq!(metric.as_str(), metric_key);
    assert_eq!(DeviceId::new(device_key.to_owned()), Some(device));
    assert_eq!(MetricId::new(metric_key.to_owned()), Some(metric));
}

#[test]
fn the_device_and_metric_pair_identifies_a_series() {
    let first_device = DeviceId::new("gpu/0").unwrap();
    let second_device = DeviceId::new("gpu/1").unwrap();
    let temperature = MetricId::new("gpu.temperature.core").unwrap();
    let utilisation = MetricId::new("gpu.utilisation").unwrap();
    let mut series = HashSet::new();

    assert!(series.insert((first_device.clone(), temperature.clone())));
    assert!(series.insert((first_device, utilisation)));
    assert!(series.insert((second_device, temperature.clone())));
    assert!(!series.insert((DeviceId::new("gpu/0").unwrap(), temperature)));
    assert_eq!(series.len(), 3);
}

#[test]
fn floating_point_values_require_finite_numbers() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(FiniteF64::new(value), None);
    }

    for value in [-12.5, 0.0, 59.94, f64::MAX] {
        assert_eq!(FiniteF64::new(value).unwrap().get(), value);
    }
}

#[test]
fn each_value_has_its_own_unit() {
    let cases = [
        (MetricValue::Count(u64::MAX), MeasurementUnit::Count),
        (MetricValue::Bytes(u64::MAX), MeasurementUnit::Bytes),
        (
            MetricValue::BytesPerSecond(FiniteF64::new(500.5).unwrap()),
            MeasurementUnit::BytesPerSecond,
        ),
        (
            MetricValue::Hertz(FiniteF64::new(59.94).unwrap()),
            MeasurementUnit::Hertz,
        ),
        (
            MetricValue::Percent(FiniteF64::new(75.5).unwrap()),
            MeasurementUnit::Percent,
        ),
        (
            MetricValue::Celsius(FiniteF64::new(-12.5).unwrap()),
            MeasurementUnit::Celsius,
        ),
        (
            MetricValue::Watts(FiniteF64::new(12.75).unwrap()),
            MeasurementUnit::Watts,
        ),
        (
            MetricValue::Volts(FiniteF64::new(1.25).unwrap()),
            MeasurementUnit::Volts,
        ),
        (
            MetricValue::RevolutionsPerMinute(FiniteF64::new(1400.0).unwrap()),
            MeasurementUnit::RevolutionsPerMinute,
        ),
        (
            MetricValue::Seconds(Duration::from_nanos(25)),
            MeasurementUnit::Seconds,
        ),
        (MetricValue::Boolean(true), MeasurementUnit::Boolean),
    ];

    for (value, unit) in cases {
        assert_eq!(value.unit(), unit);
        let state = MetricState::Available(value);
        assert_eq!(state.unit(), unit);
        assert_eq!(state.value(), Some(value));
    }
}

#[test]
fn available_zero_and_false_remain_values() {
    for value in [
        MetricValue::Count(0),
        MetricValue::Bytes(0),
        MetricValue::Percent(FiniteF64::new(0.0).unwrap()),
        MetricValue::Seconds(Duration::ZERO),
        MetricValue::Boolean(false),
    ] {
        assert_eq!(MetricState::Available(value).value(), Some(value));
    }
}

#[test]
fn unavailable_states_have_units_and_distinct_reasons_without_values() {
    let reasons = [
        Unavailability::Unsupported,
        Unavailability::PermissionDenied,
        Unavailability::Stale,
        Unavailability::CollectionFailed,
    ];
    let states = reasons.map(|reason| MetricState::Unavailable {
        unit: MeasurementUnit::Count,
        reason,
    });
    let zero = MetricState::Available(MetricValue::Count(0));

    for (index, state) in states.iter().enumerate() {
        assert_eq!(state.unit(), MeasurementUnit::Count);
        assert_eq!(state.value(), None);
        assert_ne!(*state, zero);
        assert!(!states[..index].contains(state));
    }
}

#[test]
fn snapshots_preserve_reading_order_and_timestamps() {
    let observed_at = UNIX_EPOCH + Duration::from_nanos(15);
    let earlier = UNIX_EPOCH - Duration::from_nanos(10);
    let captured_at = UNIX_EPOCH + Duration::from_secs(1);
    let metric_id = MetricId::new("memory.used").unwrap();
    let first = TelemetryReading {
        device_id: DeviceId::new("memory/node/0").unwrap(),
        metric_id: metric_id.clone(),
        observed_at,
        state: MetricState::Available(MetricValue::Bytes(0)),
    };
    let second = TelemetryReading {
        device_id: DeviceId::new("memory/node/1").unwrap(),
        metric_id,
        observed_at: earlier,
        state: MetricState::Unavailable {
            unit: MeasurementUnit::Bytes,
            reason: Unavailability::PermissionDenied,
        },
    };
    let snapshot = TelemetrySnapshot::new(captured_at, vec![first.clone(), second.clone()]);

    assert_eq!(snapshot.captured_at(), captured_at);
    assert_eq!(snapshot.readings(), &[first, second]);
}

#[test]
fn snapshots_can_be_empty() {
    let snapshot = TelemetrySnapshot::new(UNIX_EPOCH, Vec::new());

    assert_eq!(snapshot.captured_at(), UNIX_EPOCH);
    assert!(snapshot.readings().is_empty());
}
