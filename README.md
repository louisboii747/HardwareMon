<p align="center">
  <img src="assets/branding/hardwaremon-logo.svg" alt="HardwareMon logo" width="144" height="144">
</p>

<h1 align="center">HardwareMon</h1>

<p align="center">Cross-platform hardware monitoring. Rebuilding in Rust.</p>

<p align="center">
  <a href="#the-next-generation"><img src="https://img.shields.io/badge/status-rewrite%20planned-5261D1?style=flat-square" alt="Status: rewrite planned"></a>
  <a href="#planned-architecture"><img src="https://img.shields.io/badge/foundation-Rust-5261D1?style=flat-square" alt="Planned foundation: Rust"></a>
  <a href="https://github.com/louisboii747/HardwareMon/releases"><img src="https://img.shields.io/github/v/release/louisboii747/HardwareMon?style=flat-square" alt="Current release"></a>
  <a href="https://github.com/louisboii747/HardwareMon/releases"><img src="https://img.shields.io/github/downloads/louisboii747/HardwareMon/total?style=flat-square" alt="Total downloads"></a>
</p>

<p align="center">
  <a href="https://github.com/louisboii747/HardwareMon/releases">Download</a> ·
  <a href="https://hardwaremon-site.pages.dev/">Website</a> ·
  <a href="README.current.md">Current release documentation</a> ·
  <a href="https://github.com/louisboii747/HardwareMon/issues">Feedback</a>
</p>

<p align="center">
  <img src="assets/branding/transition.gif" width="720" alt="Planned transition from Flutter and Python to native interfaces, a Rust engine and direct OS APIs">
</p>

HardwareMon started as a small Python hardware monitor. Today it supports Windows, Linux, macOS and Android, with a native iOS implementation in development. It includes historical analytics, gaming sessions, benchmarks and plugins.

I'm planning a full rewrite across all five platforms, with a shared Rust engine and native system collectors.

> [!NOTE]
> The rewrite is planned, not yet available. Existing downloads continue to use the current implementation. See the [current release documentation](README.current.md) for installation, features and development instructions. The graphic above illustrates the proposed architecture, not a completed product.

## The next generation

The desktop application currently runs a bundled Python/FastAPI service alongside Flutter. The interface retrieves telemetry through a local HTTP API. That means running separate runtimes and serialising data that never needs to leave the machine.

I want HardwareMon to use less memory and CPU, start faster and collect more hardware data. The rewrite will address the architecture as well as the interface.

- Remove the mandatory local HTTP server, Python and Flutter runtimes from the desktop application.
- Collect data through native OS interfaces and hardware vendor libraries, including sensors the current collectors miss.
- Rebuild the desktop interface with GPU-accelerated graphs, hardware topology views and interactive timelines.
- Show the source and unit of each reading, and mark unsupported sensors as unavailable.

## Planned architecture

A reusable Rust engine will handle hardware discovery, telemetry, analytics, historical storage and benchmarking. Ordinary local monitoring should use direct in-process calls and shared snapshots, with no listening network ports by default.

| Platform | Proposed interface | Planned telemetry foundation |
| --- | --- | --- |
| Windows | Rust, GPU-accelerated UI | Win32, PDH, DXGI, SMBIOS, storage APIs and vendor libraries |
| Linux | Rust, GPU-accelerated UI | procfs, sysfs, hwmon, DRM, netlink and vendor libraries |
| macOS | SwiftUI and native rendering | Rust core, Mach, IOKit and Apple-specific bridges |
| iOS | SwiftUI, WidgetKit and ActivityKit | Rust core with permitted native Apple APIs |
| Android | Kotlin and Jetpack Compose | Rust core with Android SDK / NDK bridges |

Swift and Kotlin will remain for native Apple and Android interfaces. I'll evaluate Rust UI frameworks for Windows and Linux, including options built on wgpu, before committing to one.

Isolated plugin hosts and privileged collectors may still use separate processes where necessary. Local monitoring will not require an account or network connection.

## Planned hardware coverage

The collectors will target the following additions, subject to hardware and OS support.

| Area | Intended expansion |
| --- | --- |
| CPU | Per-core load and clocks, P/E core topology, cache, power and thermal information |
| GPU | Multiple GPU support, engine utilisation, VRAM, clocks, temperatures, power and PCIe details |
| Memory | Module inventory, configured speeds, channels, cache, swap and memory pressure |
| Storage | Physical devices, SMART/NVMe health, endurance, IOPS, latency and queue statistics |
| Motherboard | Firmware, chipset, fans, voltages and hardware topology |
| Network | Adapter statistics, link quality, errors, drops and diagnostics |
| Displays | Resolution, refresh rates, EDID and display capabilities |
| Battery | Health, cycle count, capacity, charging power and thermal state |
| Processes | Detailed resource attribution and process statistics where permitted |

Sensor support will vary by device. Android and iOS sandbox restrictions, macOS API availability and Windows driver requirements still apply. Rust cannot bypass these restrictions.

## Performance testing

The engine will sample sensors independently of the UI refresh rate, cache hardware inventory and adjust polling intervals to the cost of each query. The UI should stop rendering when hidden.

I'll benchmark startup time, memory use, idle CPU use and frame pacing against the current release with equivalent features enabled. There are no measured performance improvements to report yet.

## Development roadmap

- [ ] Establish the Rust workspace, metric model and performance baselines.
- [ ] Build native hardware discovery and core telemetry collectors.
- [ ] Prototype and benchmark the GPU-accelerated desktop interface.
- [ ] Extend platform-specific sensor coverage and native mobile integrations.
- [ ] Rebuild historical analytics, benchmarks, gaming features and plugin support.
- [ ] Validate data migration, accessibility, packaging and hardware compatibility.
- [ ] Prepare a new major release once the replacement is ready.

The roadmap may change after testing on real hardware.

## Use HardwareMon today

| Platform | Current distribution |
| --- | --- |
| Windows | Installer or WinGet |
| Ubuntu / Debian | APT / DEB |
| Fedora | DNF / RPM |
| macOS | Apple Silicon DMG |
| Android | Signed APK |

See [all current installation and update instructions](README.current.md#installation), including the Linux repositories and platform limitations.

- [GitHub Releases](https://github.com/louisboii747/HardwareMon/releases)
- [SourceForge downloads](https://sourceforge.net/projects/hardwaremon/)
- [Release verification](docs/release-verification.md)
- [Privacy policy](PRIVACY.md)

## Contributing

If you have suggestions for the rewrite, please open an issue. For hardware requests, include your OS, device model and the metric you want HardwareMon to report.

The [current implementation documentation](README.current.md) remains available for contributors working on existing code.

<sub>Transition: animated preview · [editable HyperFrames source and export instructions](assets/branding/hyperframes/README.md).</sub>
