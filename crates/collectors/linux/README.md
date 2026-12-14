# Linux CPU and memory collector

On Linux, construct `hardwaremon_linux::LinuxCollector::new()` and keep that instance across calls to `sample()`. Each call returns an owned `TelemetrySnapshot`. The caller controls the interval. `cpu_metadata()` exposes the cached model, vendor and Rust build architecture alongside the numeric telemetry. The crate exports the collector on Linux and runs the filesystem fixtures on other development targets.

| Device ID | Metric IDs | Source and meaning |
| --- | --- | --- |
| `cpu` | `cpu.utilisation` | Aggregate busy percentage over two `/proc/stat` observations. Idle and I/O wait count as idle. Guest ticks are already included in user and nice. |
| `cpu` | `cpu.logical_cores`, `cpu.physical_cores` | Online logical IDs come from `/proc/stat`. Physical cores count the distinct sysfs sibling groups represented by those IDs. |
| `cpu/N` | `cpu.utilisation`, `cpu.frequency` | Per-logical-CPU busy percentage and clock in hertz. The collector prefers `cpuinfo_cur_freq` and falls back to `scaling_cur_freq`, which may report the last requested clock. |
| `system` | `system.uptime` | Elapsed seconds from `/proc/uptime`, including suspend. |
| `memory` | `memory.total`, `memory.available`, `memory.used`, `memory.utilisation`, `memory.cached`, `memory.buffers` | `/proc/meminfo` values converted from kernel `kB` to bytes. Used is `MemTotal - MemAvailable`, and utilisation is used divided by total. Cached and buffers use the kernel fields directly. |
| `memory` | `swap.total`, `swap.used`, `swap.free` | `/proc/meminfo` swap values in bytes. Used is `SwapTotal - SwapFree`. Zero is valid for a system with swap disabled. |

The first utilisation observation, an unchanged tick count and a newly online CPU yield `Stale` until there is a measurable interval. A counter regression invalidates that interval and establishes a fresh baseline. Kernel fields, topology and frequency sources depend on the platform, VM and driver. Model and vendor use the first reported identifiers from `/proc/cpuinfo`, which can be raw Arm part and implementer codes. The build architecture describes the collector process. In a container the collector reports the view exposed by its procfs and sysfs mounts.

The collector reads CPU model and vendor at construction and refreshes cached physical topology when the online CPU set changes. Each sample reuses a text buffer and CPU counter storage. Frequency lookups still require sysfs reads for the logical CPUs. Files are read in-process with the caller's permissions, and the collector does not sleep between samples.

Kernel references cover [procfs](https://docs.kernel.org/filesystems/proc.html), [uptime](https://man7.org/linux/man-pages/man5/proc_uptime.5.html), [CPU topology](https://docs.kernel.org/admin-guide/cputopology.html) and [CPUFreq](https://docs.kernel.org/admin-guide/pm/cpufreq.html).
