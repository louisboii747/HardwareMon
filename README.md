<p align="center">
  <img src="assets/nextgen/hardwaremon-logo.svg" width="132" height="132" alt="HardwareMon logo">
</p>

<h1 align="center">HardwareMon</h1>

<p align="center"><strong>Closer to the hardware.</strong></p>

<p align="center">
  <a href="#the-next-generation"><img src="https://img.shields.io/badge/Next%20generation-Planned-5966D5?style=flat-square" alt="Next generation: planned"></a>
  <a href="#planned-architecture"><img src="https://img.shields.io/badge/Core-Rust%20%28planned%29-5966D5?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Planned Rust core"></a>
  <a href="https://github.com/louisboii747/HardwareMon/releases"><img src="https://img.shields.io/github/v/release/louisboii747/HardwareMon?style=flat-square" alt="Latest release"></a>
  <a href="https://github.com/louisboii747/HardwareMon/releases"><img src="https://img.shields.io/github/downloads/louisboii747/HardwareMon/total?style=flat-square" alt="Total release downloads"></a>
</p>

<p align="center">
  <a href="https://github.com/louisboii747/HardwareMon/releases">Downloads</a> ·
  <a href="README.current.md">Current version &amp; installation</a> ·
  <a href="https://hardwaremon-site.pages.dev/">Website</a> ·
  <a href="https://github.com/louisboii747/HardwareMon/issues">Issues</a>
</p>

<p align="center">
  <img src="assets/nextgen/transition.svg" width="960" alt="Planned transition from the Flutter and Python desktop stack to a shared Rust telemetry engine with native system APIs">
</p>

HardwareMon is a cross-platform hardware and system monitor. It began as a small Python/Tkinter project and grew into a desktop application with live telemetry, historical analytics, process management, storage and network diagnostics, benchmarking, and native mobile development.

The next major generation will be an overhaul of the application across Windows, Linux, macOS, iOS and Android, built around a shared Rust telemetry engine.

> [!IMPORTANT]
> The Rust overhaul is planned, not released. Existing releases remain available. The architecture, feature list and roadmap below describe the intended direction; performance improvements and hardware coverage still need to be measured and tested.

## The next generation

A hardware monitor should have a small footprint on the system it monitors. Today, the Flutter desktop application launches a bundled Python/FastAPI process and communicates with it through a local HTTP API. That architecture helped HardwareMon grow, but it introduces runtime, process and serialization overhead that we want to remove from ordinary local monitoring.

The new foundation will bring telemetry collection, data processing and desktop rendering closer together. We want to make better use of native OS and vendor interfaces, collect more meaningful hardware data, and build a responsive interface without unnecessary background work.

The goal is to:

- Replace the Python/FastAPI desktop telemetry backend with Rust and remove the mandatory local web server.
- Replace Flutter on Windows and Linux with a native, GPU-accelerated Rust interface.
- Share the Rust telemetry model and engine across platforms while retaining SwiftUI and Kotlin/Compose where they provide better native integration.
- Expand hardware detection beyond headline CPU, GPU and memory statistics.
- Measure startup time, memory, CPU usage and rendering performance against the current application.
- Report unavailable or restricted readings explicitly, rather than inventing sensor values.

Rust does not grant additional OS permissions by itself. Dedicated collectors, native APIs and careful handling of permissions are what will expand HardwareMon's coverage.

## Planned architecture

| Platform | Intended interface | Telemetry foundation |
| --- | --- | --- |
| Windows | Rust, GPU-accelerated | Rust + Win32, PDH, DXGI and vendor APIs |
| Linux | Rust, GPU-accelerated | Rust + procfs, sysfs, hwmon, DRM and vendor APIs |
| macOS | SwiftUI, Metal where appropriate | Rust + Mach, IOKit and native Swift bridges |
| iOS | SwiftUI | Rust shared logic + permitted Apple APIs |
| Android | Kotlin / Jetpack Compose | Rust shared logic + permitted Android APIs |

The Rust desktop UI framework is still to be selected after prototyping. The shared engine will expose typed telemetry snapshots, use adaptive sampling and keep ordinary local monitoring in-process. Optional privileged or compatibility collectors may still require separate processes; those should use narrowly scoped permissions and suitable local IPC.

Existing Windows sensor support through LibreHardwareMonitor should remain available until replacement collectors can match its coverage. Mobile platforms will continue to respect sandboxing and public API restrictions.

## Hardware monitoring

The overhaul is an opportunity to expand what HardwareMon can tell you about your system.

| Area | Planned additions |
| --- | --- |
| CPU | Per-core utilisation, topology, clocks, cache details, power and throttling |
| GPU | Multi-GPU discovery, VRAM capacity, engine utilisation, clocks, fans and PCIe details |
| Memory | DIMM inventory, configured speeds, channels, pressure and swap activity |
| Storage | Detailed SMART/NVMe health, endurance, IOPS, latency and physical drive topology |
| Motherboard | Board and firmware inventory, available temperatures, fans and voltage sensors |
| Networking | Link errors, retransmissions, Wi-Fi signal and connection diagnostics |
| Displays | EDID, active resolution, refresh rate and supported display capabilities |
| Battery | Health, cycle count, capacity and charging power where exposed |
| Processes | Richer resource attribution, threads and I/O where the OS permits |

Availability will vary by device, driver, permissions and operating system. HardwareMon should identify the source and availability of each reading. The aim is to expose the information a platform genuinely provides, not to force every platform into an identical feature set.

## Roadmap

These are proposed milestones, not completed features or release dates.

1. Establish a Rust workspace, shared telemetry types and performance baselines for the current application.
2. Implement native CPU, memory and hardware discovery collectors on Windows and Linux.
3. Prototype GPU-accelerated desktop rendering and compare its resource use with the current Flutter application.
4. Expand sensor, storage, network and process coverage; test across real hardware.
5. Integrate the shared Rust foundation with the existing Apple and Android native applications.
6. Migrate history, benchmarks, alerts, overlays and other existing features; validate packaging, accessibility and release readiness.

The current application will remain available during the transition. New releases should be based on tested feature coverage and measured performance rather than a fixed deadline.

## Current releases

The existing generation is still available from [GitHub Releases](https://github.com/louisboii747/HardwareMon/releases).

| Platform | Current distribution |
| --- | --- |
| Windows | Installer / WinGet |
| Debian / Ubuntu | APT / DEB |
| Fedora | DNF / RPM |
| Flatpak | Experimental |
| macOS | Apple Silicon DMG (ad-hoc signed; not notarized) |
| Android | Signed APK |
| iOS | Native source in the repository; public distribution not confirmed here |

For installation commands, screenshots, existing features and development instructions, see the [current-generation README](README.current.md). Android-specific build instructions and API limitations are documented in [android/README.md](android/README.md).

Release integrity and provenance guidance is available in [release verification](docs/release-verification.md). See the [privacy policy](PRIVACY.md) for information about local data handling.

## Contributing

Ideas, bug reports and contributions are welcome. During the overhaul, hardware compatibility reports, collector research, UI prototypes and reproducible performance measurements will be especially useful.

Please distinguish proposed functionality from working functionality when opening an issue or pull request.

<p align="center">
  <a href="https://github.com/louisboii747/HardwareMon/issues">Report an issue or propose a feature</a> ·
  <a href="https://github.com/louisboii747/HardwareMon/releases">Releases</a> ·
  <a href="https://hardwaremon-site.pages.dev/">Website</a>
</p>
