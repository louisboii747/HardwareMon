use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use hardwaremon_core::telemetry::{
    FiniteF64, MeasurementUnit, MetricState, MetricValue, TelemetrySnapshot, Unavailability,
};

use crate::collector::LinuxCollector;

const CPUINFO: &str = "processor : 0\nvendor_id : GenuineIntel\nmodel name : Fixture CPU\n\n\
                      processor : 2\nvendor_id : GenuineIntel\nmodel name : Fixture CPU\n";
const FIRST_STAT: &str = "cpu  40 0 20 140 4 2 4 0 10 0\n\
                          cpu0 20 0 10 70 2 1 2 0 5 0\n\
                          cpu2 20 0 10 70 2 1 2 0 5 0\n\
                          intr 0\n";
const SECOND_STAT: &str = "cpu  60 0 25 164 8 2 4 0 22 0\n\
                           cpu0 40 0 15 84 3 1 2 0 17 0\n\
                           cpu2 20 0 10 80 5 1 2 0 5 0\n\
                           intr 0\n";
const MEMINFO: &str = "MemTotal:       8192 kB\nMemFree:         1024 kB\n\
                       MemAvailable:   6144 kB\nBuffers:          128 kB\n\
                       Cached:          2048 kB\nSwapCached:         64 kB\n\
                       SwapTotal:       4096 kB\nSwapFree:        3072 kB\n";

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "hardwaremon-linux-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn topology(&self, id: u32, siblings: &str) {
        self.write(&format!("cpu/cpu{id}/topology/physical_package_id"), "0\n");
        self.write(&format!("cpu/cpu{id}/topology/core_cpus_list"), siblings);
    }

    fn collector(&self) -> LinuxCollector {
        LinuxCollector::with_roots(self.0.join("proc"), self.0.join("cpu"))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn metric(snapshot: &TelemetrySnapshot, device: &str, key: &str) -> MetricState {
    let mut readings = snapshot.readings().iter().filter(|reading| {
        reading.device_id.as_str() == device && reading.metric_id.as_str() == key
    });
    let reading = readings
        .next()
        .unwrap_or_else(|| panic!("missing metric {device}/{key}"));
    assert!(readings.next().is_none(), "duplicate metric {device}/{key}");
    assert!(reading.observed_at <= snapshot.captured_at());
    reading.state
}

fn unavailable(unit: MeasurementUnit, reason: Unavailability) -> MetricState {
    MetricState::Unavailable { unit, reason }
}

fn percent(value: f64) -> MetricState {
    MetricState::Available(MetricValue::Percent(FiniteF64::new(value).unwrap()))
}

#[test]
fn first_cpu_sample_collects_inventory_uptime_and_clocks() {
    let fixture = Fixture::new();
    fixture.write("proc/cpuinfo", CPUINFO);
    fixture.write("proc/stat", FIRST_STAT);
    fixture.write("proc/uptime", "123.25 180.50\n");
    fixture.topology(0, "0,2\n");
    fixture.topology(2, "0,2\n");
    fixture.write("cpu/cpu0/cpufreq/cpuinfo_cur_freq", "2450000\n");
    fixture.write("cpu/cpu0/cpufreq/scaling_cur_freq", "2600000\n");
    fixture.write("cpu/cpu2/cpufreq/scaling_cur_freq", "2700000\n");

    let mut collector = fixture.collector();
    let snapshot = collector.sample();
    let metadata = collector.cpu_metadata();
    assert_eq!(metadata.model(), Ok("Fixture CPU"));
    assert_eq!(metadata.vendor(), Ok("GenuineIntel"));
    assert_eq!(metadata.architecture(), std::env::consts::ARCH);
    for (key, count) in [("cpu.logical_cores", 2), ("cpu.physical_cores", 1)] {
        assert_eq!(
            metric(&snapshot, "cpu", key).value(),
            Some(MetricValue::Count(count))
        );
    }
    assert_eq!(
        metric(&snapshot, "system", "system.uptime").value(),
        Some(MetricValue::Seconds(Duration::from_millis(123_250)))
    );
    for device in ["cpu", "cpu/0", "cpu/2"] {
        assert_eq!(
            metric(&snapshot, device, "cpu.utilisation"),
            unavailable(MeasurementUnit::Percent, Unavailability::Stale)
        );
    }
    for (device, hz) in [("cpu/0", 2_450_000_000.0), ("cpu/2", 2_700_000_000.0)] {
        assert_eq!(
            metric(&snapshot, device, "cpu.frequency").value(),
            FiniteF64::new(hz).map(MetricValue::Hertz)
        );
    }
}

#[test]
fn cpu_uses_successive_deltas_and_ignores_guest_double_counting() {
    let fixture = Fixture::new();
    fixture.write("proc/stat", FIRST_STAT);
    let mut collector = fixture.collector();
    collector.sample();
    fixture.write("proc/stat", SECOND_STAT);
    let snapshot = collector.sample();
    assert_eq!(
        metric(&snapshot, "cpu", "cpu.utilisation"),
        percent(100.0 * 25.0 / 53.0)
    );
    assert_eq!(metric(&snapshot, "cpu/0", "cpu.utilisation"), percent(62.5));
    assert_eq!(metric(&snapshot, "cpu/2", "cpu.utilisation"), percent(0.0));

    assert_eq!(
        metric(&collector.sample(), "cpu", "cpu.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::Stale)
    );
}

#[test]
fn counter_regression_invalidates_interval_and_rebases() {
    let fixture = Fixture::new();
    fixture.write("proc/stat", "cpu  20 0 5 25\ncpu0 20 0 5 25\n");
    let mut collector = fixture.collector();
    collector.sample();

    fixture.write("proc/stat", "cpu  10 0 5 65\ncpu0 10 0 5 65\n");
    assert_eq!(
        metric(&collector.sample(), "cpu/0", "cpu.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::CollectionFailed)
    );
    fixture.write("proc/stat", "cpu  15 0 5 70\ncpu0 15 0 5 70\n");
    assert_eq!(
        metric(&collector.sample(), "cpu/0", "cpu.utilisation"),
        percent(50.0)
    );
}

#[test]
fn cpu_metadata_and_topology_are_cached_until_topology_changes() {
    let fixture = Fixture::new();
    fixture.write("proc/cpuinfo", CPUINFO);
    fixture.write("proc/stat", FIRST_STAT);
    fixture.topology(0, "0,2\n");
    fixture.topology(2, "0,2\n");
    let mut collector = fixture.collector();
    collector.sample();

    fixture.write("proc/cpuinfo", "model name : Replaced CPU\n");
    fixture.topology(0, "0\n");
    fixture.topology(2, "2\n");
    let snapshot = collector.sample();
    assert_eq!(collector.cpu_metadata().model(), Ok("Fixture CPU"));
    assert_eq!(
        metric(&snapshot, "cpu", "cpu.physical_cores").value(),
        Some(MetricValue::Count(1))
    );

    fixture.write(
        "proc/stat",
        "cpu  42 0 21 160\ncpu0 21 0 11 80\ncpu2 21 0 10 80\ncpu8 1 0 0 0\n",
    );
    fixture.topology(8, "8\n");
    let snapshot = collector.sample();
    assert_eq!(
        metric(&snapshot, "cpu", "cpu.physical_cores").value(),
        Some(MetricValue::Count(3))
    );
    assert_eq!(
        metric(&snapshot, "cpu", "cpu.logical_cores").value(),
        Some(MetricValue::Count(3))
    );
    assert_eq!(
        metric(&snapshot, "cpu/8", "cpu.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::Stale)
    );
}

#[test]
fn meminfo_uses_available_memory_and_distinct_cache_and_swap_fields() {
    let fixture = Fixture::new();
    fixture.write("proc/meminfo", MEMINFO);
    let snapshot = fixture.collector().sample();
    for (key, value) in [
        ("memory.total", 8_388_608),
        ("memory.available", 6_291_456),
        ("memory.used", 2_097_152),
        ("memory.cached", 2_097_152),
        ("memory.buffers", 131_072),
        ("swap.total", 4_194_304),
        ("swap.used", 1_048_576),
        ("swap.free", 3_145_728),
    ] {
        assert_eq!(
            metric(&snapshot, "memory", key).value(),
            Some(MetricValue::Bytes(value)),
            "{key}"
        );
    }
    assert_eq!(
        metric(&snapshot, "memory", "memory.utilisation"),
        percent(25.0)
    );
}

#[test]
fn disabled_swap_is_a_valid_zero_and_missing_fields_are_unavailable() {
    let fixture = Fixture::new();
    fixture.write(
        "proc/meminfo",
        "MemTotal: 8192 kB\nMemFree: 1024 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n",
    );
    let snapshot = fixture.collector().sample();
    for key in ["swap.total", "swap.used", "swap.free"] {
        assert_eq!(
            metric(&snapshot, "memory", key).value(),
            Some(MetricValue::Bytes(0)),
            "{key}"
        );
    }
    for key in [
        "memory.available",
        "memory.used",
        "memory.cached",
        "memory.buffers",
    ] {
        assert_eq!(
            metric(&snapshot, "memory", key),
            unavailable(MeasurementUnit::Bytes, Unavailability::Unsupported),
            "{key}"
        );
    }
    assert_eq!(
        metric(&snapshot, "memory", "memory.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::Unsupported)
    );
}

#[test]
fn malformed_data_remains_local_to_the_affected_measurements() {
    let fixture = Fixture::new();
    fixture.write("proc/cpuinfo", "CPU implementer : 0x41\nCPU part : 0xd0c\n");
    fixture.write(
        "proc/stat",
        "cpu  2 0 5 25\ncpu0 20 0 bad 25\ncpu2 2 0 5 25\n",
    );
    fixture.write("proc/uptime", "NaN 0.0\n");
    fixture.write("cpu/cpu0/cpufreq/scaling_cur_freq", "-200\n");
    fixture.write("proc/meminfo", "MemTotal: 8192 kB\nMemAvailable: 8193 kB\nCached: 18446744073709551615 kB\nBuffers: 42 MB\nSwapTotal: 10 kB\nSwapFree: 11 kB\n");
    let mut collector = fixture.collector();
    let snapshot = collector.sample();
    assert_eq!(collector.cpu_metadata().vendor(), Ok("0x41"));
    assert_eq!(collector.cpu_metadata().model(), Ok("0xd0c"));
    assert_eq!(
        metric(&snapshot, "cpu/0", "cpu.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::CollectionFailed)
    );
    assert_eq!(
        metric(&snapshot, "cpu/2", "cpu.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::Stale)
    );
    assert_eq!(
        metric(&snapshot, "cpu/0", "cpu.frequency"),
        unavailable(MeasurementUnit::Hertz, Unavailability::CollectionFailed)
    );
    assert_eq!(
        metric(&snapshot, "cpu/2", "cpu.frequency"),
        unavailable(MeasurementUnit::Hertz, Unavailability::Unsupported)
    );
    assert_eq!(
        metric(&snapshot, "system", "system.uptime"),
        unavailable(MeasurementUnit::Seconds, Unavailability::CollectionFailed)
    );
    assert_eq!(
        metric(&snapshot, "cpu", "cpu.physical_cores"),
        unavailable(MeasurementUnit::Count, Unavailability::Unsupported)
    );
    assert_eq!(
        metric(&snapshot, "memory", "memory.total").value(),
        Some(MetricValue::Bytes(8_388_608))
    );
    for key in [
        "memory.available",
        "memory.used",
        "memory.cached",
        "memory.buffers",
        "swap.free",
        "swap.used",
    ] {
        assert_eq!(
            metric(&snapshot, "memory", key),
            unavailable(MeasurementUnit::Bytes, Unavailability::CollectionFailed),
            "{key}"
        );
    }
}

#[test]
fn missing_stat_invalidates_previous_counters_but_keeps_cpu_identity() {
    let fixture = Fixture::new();
    fixture.write("proc/stat", FIRST_STAT);
    let mut collector = fixture.collector();
    collector.sample();
    fs::remove_file(fixture.0.join("proc/stat")).unwrap();
    let snapshot = collector.sample();
    assert_eq!(
        metric(&snapshot, "cpu/0", "cpu.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::Unsupported)
    );
    fixture.write("proc/stat", SECOND_STAT);
    assert_eq!(
        metric(&collector.sample(), "cpu/0", "cpu.utilisation"),
        unavailable(MeasurementUnit::Percent, Unavailability::Stale)
    );
}
