use super::*;
use hardwaremon_core::telemetry::{
    DeviceId, FiniteF64, MeasurementUnit, MetricId, MetricState, MetricValue, TelemetryReading,
    TelemetrySnapshot, Unavailability,
};
use std::time::UNIX_EPOCH;

fn options(args: &[&str]) -> Result<Option<Options>, String> {
    parse(args.iter().map(Into::into))
}

#[test]
fn single_sample_and_watch_options() {
    assert_eq!(options(&[]), Ok(Some(Options::default())));
    assert_eq!(options(&["--help"]), Ok(None));
    assert_eq!(
        options(&["--watch"]).unwrap().unwrap().interval,
        Some(Duration::from_secs(1))
    );
    for args in [
        &["--interval-ms", "25", "--json"][..],
        &["--interval-ms", "25", "--watch", "--json"],
    ] {
        assert_eq!(
            options(args),
            Ok(Some(Options {
                json: true,
                interval: Some(Duration::from_millis(25))
            }))
        );
    }
}

#[test]
fn invalid_arguments_are_rejected() {
    for args in [
        &["--interval-ms"][..],
        &["--unknown"],
        &["--interval-ms", "0"],
        &["--interval-ms", "-1"],
        &["--interval-ms", "4294967296"],
        &["--interval-ms", "NaN"],
    ] {
        assert!(options(args).is_err(), "{args:?}");
    }
}

fn fixture() -> TelemetrySnapshot {
    use MetricValue::*;
    use Unavailability::*;
    let states = [
        ("swap.used", Ok(Bytes(0))),
        ("memory.total", Ok(Bytes(1 << 30))),
        ("cpu.frequency", Ok(Hertz(FiniteF64::new(2.5e9).unwrap()))),
        ("system.uptime", Ok(Seconds(Duration::from_millis(1250)))),
        ("cpu.utilisation", Err((MeasurementUnit::Percent, Stale))),
        ("cpu.frequency", Err((MeasurementUnit::Hertz, Unsupported))),
        (
            "cpu.frequency",
            Err((MeasurementUnit::Hertz, PermissionDenied)),
        ),
        (
            "cpu.frequency",
            Err((MeasurementUnit::Hertz, CollectionFailed)),
        ),
    ];
    let readings = states
        .into_iter()
        .enumerate()
        .map(|(i, (id, state))| TelemetryReading {
            device_id: DeviceId::new(format!("device/{i}")).unwrap(),
            metric_id: MetricId::new(id).unwrap(),
            observed_at: UNIX_EPOCH + Duration::from_millis(5),
            state: match state {
                Ok(value) => MetricState::Available(value),
                Err((unit, reason)) => MetricState::Unavailable { unit, reason },
            },
        })
        .collect::<Vec<_>>();
    TelemetrySnapshot::new(UNIX_EPOCH + Duration::from_millis(10), readings)
}

const CPU: output::Cpu<'static> = output::Cpu {
    model: Ok("Fixture \"CPU\""),
    vendor: Err(Unavailability::PermissionDenied),
    architecture: "test",
};

#[test]
fn json_preserves_raw_units_timestamps_states_and_record_boundaries() {
    let mut bytes = Vec::new();
    let snapshot = fixture();
    for _ in 0..2 {
        output::json(&mut bytes, CPU, &snapshot).unwrap();
    }
    let text = String::from_utf8(bytes).unwrap();
    assert_eq!(text.lines().count(), 2);
    for line in text.lines() {
        let record: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(record["captured_at_ms"], 10);
        assert_eq!(record["cpu_model"]["value"], CPU.model.unwrap());
        assert_eq!(record["cpu_vendor"]["status"], "permission_denied");
        let items = record["readings"].as_array().unwrap();
        assert_eq!(items.len(), snapshot.readings().len());
        assert_eq!(
            items[0],
            serde_json::json!({
                "device_id":"device/0", "metric_id":"swap.used", "observed_at_ms":5,
                "unit":"B", "status":"available", "value":0
            })
        );
        assert_eq!(items[2]["unit"], "Hz");
        assert_eq!(items[2]["value"], 2.5e9);
        assert_eq!(items[3]["value"], 1.25);
        assert_eq!(items[4]["unit"], "%");
        for (item, status) in items[4..].iter().zip([
            "stale",
            "unsupported",
            "permission_denied",
            "collection_failed",
        ]) {
            assert_eq!(item["status"], status);
            assert!(item.get("value").unwrap().is_null());
        }
    }
}

#[test]
fn human_output_labels_values_and_failures() {
    let mut bytes = Vec::new();
    output::human(&mut bytes, CPU, &fixture()).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    for expected in [
        "Used swap",
        "0 B",
        "1.00 GiB",
        "2500.000 MHz",
        "1.25 s",
        "stale",
        "unsupported",
        "permission denied",
        "collection failed",
    ] {
        assert!(text.contains(expected), "missing {expected} in {text}");
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[test]
fn unsupported_platform_cannot_start_watch() {
    let options = options(&["--watch", "--json"]).unwrap().unwrap();
    assert_eq!(run(options).unwrap_err().kind(), io::ErrorKind::Unsupported);
}
