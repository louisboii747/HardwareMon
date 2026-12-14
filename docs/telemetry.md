# Planned telemetry coverage

All items below are candidates, not implemented features or guarantees.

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

Track per-OS capability status in tests and documentation as collectors land. Missing, permission-denied, stale and failed samples must not appear as zero. Record units, source, sampling timestamp and device identity. Use least privilege, respect mobile sandboxes and do not promise vendor-only readings on unsupported hardware.
