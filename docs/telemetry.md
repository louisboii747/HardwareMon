# Telemetry

## Core model

The `hardwaremon_core::telemetry` module defines telemetry types using the Rust standard library.

- `DeviceId` and `MetricId` are case-sensitive keys that reject blank input. Reuse the same device key across observations and keep it distinct from keys for other devices. Use a metric key with a consistent meaning and unit. The pair identifies a device's metric.
- Available readings carry a `MetricValue` whose variant determines its `MeasurementUnit`. Counts and byte totals use `u64`, fractional values are finite, and durations retain subsecond precision. `100.0` represents 100 percent.
- Unavailable readings carry the expected unit and a reason. `Unsupported` means the metric is unavailable on that source. `PermissionDenied` indicates access was denied. `Stale` indicates the last observation is too old to use or that the collector needs a fresh comparison sample. `CollectionFailed` records a failed collection attempt. The state's `value()` returns `None` for all four and `Some` for measured values, including zero and false.
- `TelemetryReading::observed_at` records when the value or availability state was observed. `TelemetrySnapshot::captured_at()` records when the snapshot was assembled. Both use `SystemTime`. A snapshot owns its readings in input order and exposes them through a shared slice.

## Linux telemetry

The [Linux collector](../crates/collectors/linux/README.md) emits CPU utilisation and frequency, core counts, system uptime, physical memory and swap readings. Its documentation lists the metric IDs, kernel sources and availability rules.

## macOS telemetry

The [macOS collector](../crates/collectors/macos/README.md) reports CPU model, vendor when exposed, build architecture, physical and logical core counts and aggregate utilisation. It emits only the three numeric readings on device `cpu`.

## Development CLI output

The [CLI](../README.md#development-telemetry-cli) prints CPU metadata and one row per reading. Device IDs such as `cpu/0` identify logical CPUs. Text output scales byte totals using binary units, displays clocks in MHz and shows uptime in seconds.

With `--json`, stdout contains one complete JSON object per line. Each snapshot includes the following fields.

- `captured_at_ms` records Unix time in milliseconds.
- `architecture` identifies the build architecture. `cpu_model` and `cpu_vendor` each contain a `status` and a string or null `value`. Arm systems may report raw identifiers.
- `readings` contains objects with `device_id`, `metric_id`, `observed_at_ms` (Unix milliseconds), `unit`, `status` and `value`. Match readings by the device and metric pair. Online CPUs can change between snapshots.
- Current units are `count`, `B`, `Hz`, `%` and `s`. Byte totals and counts are integers. Seconds can include fractions. Percentages use 100 for full utilisation.
- `available` preserves the measured value, including zero. The statuses `unsupported`, `permission_denied`, `stale` and `collection_failed` each carry a null value. First observations, newly online CPUs and intervals with no tick changes can produce stale CPU utilisation.

## Planned telemetry coverage

These are candidate measurements for native collectors.

| Domain | Candidates |
| --- | --- |
| CPU | Per-core load/clocks, topology, cache, power, thermals |
| GPU | Multi-GPU inventory, utilisation, VRAM, clocks, temperatures, power |
| Memory | Capacity, usage, pressure, swap, module inventory, speeds |
| Storage | Device topology, throughput, IOPS, latency, SMART/NVMe health |
| Network | Interfaces, throughput, link state, errors and drops |
| Board | Firmware, chipset, fan speeds and voltages |
| Display | Resolution, refresh rate, EDID and capabilities |
| Battery | Capacity, health, cycles, charge state/power |
| Processes | Per-process resource use where permitted |

Track per-OS capability status in tests and documentation as collectors land. Record the source of each sample. Use least privilege, respect mobile sandboxes and do not promise vendor-only readings on unsupported hardware.
