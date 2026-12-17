# macOS CPU collector

Keep one `hardwaremon_macos::MacosCollector::new()` across calls to `sample()`. Each call returns an owned `TelemetrySnapshot`. The caller sets the interval.

`cpu_metadata()` exposes the Rust build architecture and caches the results of reading `machdep.cpu.brand_string` and `machdep.cpu.vendor` at construction. Architecture describes the process, which can differ from the hardware under Rosetta. Both keys are optional. An absent vendor key on Apple Silicon yields `Unsupported`. The collector never infers a vendor from the model.

| Device | Metric | Source |
| --- | --- | --- |
| `cpu` | `cpu.physical_cores` | `hw.physicalcpu` |
| `cpu` | `cpu.logical_cores` | `hw.logicalcpu` |
| `cpu` | `cpu.utilisation` | Mach `host_statistics(HOST_CPU_LOAD_INFO)` |

Each sample reads both [core counts](https://developer.apple.com/documentation/kernel/1387446-sysctlbyname/determining_system_capabilities) independently. Aggregate utilisation is 100 times the sum of user, system and nice tick deltas divided by all four deltas including idle. The first sample and an interval with no ticks are `Stale`. A decrease in any counter, including wraparound, yields `CollectionFailed` and the current counters become the new baseline. A failed Mach read clears the baseline.

Missing keys and unsupported operations yield `Unsupported`. Access errors yield `PermissionDenied`. Malformed responses, nonpositive counts and other errors yield `CollectionFailed`. Per-core load, frequency, memory and thermal readings are outside this collector's current coverage.

Only `native.rs` permits unsafe Rust. Read-only `sysctlbyname` calls use bounded stack buffers. The Mach output uses the SDK layout and integer count from `mach/host_info.h`. Each call releases its host port send right even when statistics collection fails. Collection runs in-process with the caller's permissions.
