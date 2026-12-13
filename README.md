<p align="center">
  <img src="assets/branding/hardwaremon-logo.svg" alt="HardwareMon logo" width="144" height="144">
</p>

<h1 align="center">HardwareMon</h1>

<p align="center">Know more about your hardware. Use less of it.</p>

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
  <img src="assets/branding/transition.svg" width="960" alt="Planned transition from Flutter and Python to native interfaces, a Rust engine and direct OS APIs">
</p>

HardwareMon is a cross-platform hardware monitor for Windows, Linux, macOS and Android, with native iOS development in the repository. It began as a small Python application and grew into a monitoring suite with historical analytics, gaming sessions, benchmarks, plugins and native distribution.

The next step is a complete overhaul, built around Rust and direct integration with each operating system.

> [!NOTE]
> The rewrite is planned, not yet available. Existing downloads continue to use the current implementation. See the [current release documentation](README.current.md) for installation, features and development instructions. The graphic above illustrates the proposed architecture, not a completed product.

## The next generation

HardwareMon should tell you as much as possible about your machine without becoming a noticeable workload itself.

The current desktop application uses Flutter and a bundled Python/FastAPI service, communicating over a local HTTP API. This architecture helped HardwareMon grow across platforms, but introduces multiple runtimes, process and serialisation overhead, and limits how directly the interface can interact with telemetry.

We're planning to replace that architecture rather than simply porting the existing code.

- **Less overhead.** Replace the mandatory local HTTP server, Python and Flutter runtimes with compiled native code. Measure memory, CPU, startup time and frame pacing against the existing releases.
- **Deeper monitoring.** Build dedicated platform collectors using kernel interfaces, native system APIs and vendor libraries instead of relying on a lowest-common-denominator data model.
- **A new visual identity.** Rebuild the interface with responsive GPU-accelerated graphs, hardware topology, interactive timelines and smooth, refresh-rate-aware motion.
- **Trustworthy data.** Report the source, unit and availability of each metric. Never substitute a fabricated reading when hardware or an OS does not expose it.

## Planned architecture

A reusable Rust engine will handle hardware discovery, telemetry, analytics, historical storage and benchmarking. Ordinary local monitoring should use direct in-process calls and shared snapshots, with no listening network ports by default.

| Platform | Proposed interface | Planned telemetry foundation |
| --- | --- | --- |
| Windows | Rust, GPU-accelerated UI | Win32, PDH, DXGI, SMBIOS, storage APIs and vendor libraries |
| Linux | Rust, GPU-accelerated UI | procfs, sysfs, hwmon, DRM, netlink and vendor libraries |
| macOS | SwiftUI and native rendering | Rust core, Mach, IOKit and Apple-specific bridges |
| iOS | SwiftUI, WidgetKit and ActivityKit | Rust core with permitted native Apple APIs |
| Android | Kotlin and Jetpack Compose | Rust core with Android SDK / NDK bridges |

Rust will be the shared foundation, not a requirement to replace every useful native platform integration. The Windows and Linux UI framework is still to be evaluated; wgpu-based rendering is a candidate. Swift and Kotlin will remain where they provide a better platform experience.

Isolated plugin hosts and privileged collectors may still use separate processes where necessary. Local monitoring will not require an account or network connection.

## Beyond basic hardware monitoring

The planned collectors will aim to expose more information where the hardware, drivers, permissions and operating system allow it.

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

## Performance by design

A hardware monitor should not have to choose between a fluid interface and low resource use.

The new engine will separate telemetry sampling from rendering, cache static hardware inventory, use adaptive collection intervals and avoid rendering when the interface is not visible. Expensive queries will be scheduled only when needed.

We will establish repeatable baselines for the current release and compare them with the Rust prototypes at equivalent functionality. Performance improvements are goals, not measured claims at this stage.

## Development roadmap

- [ ] Establish the Rust workspace, metric model and performance baselines.
- [ ] Build native hardware discovery and core telemetry collectors.
- [ ] Prototype and benchmark the GPU-accelerated desktop interface.
- [ ] Extend platform-specific sensor coverage and native mobile integrations.
- [ ] Rebuild historical analytics, benchmarks, gaming features and plugin support.
- [ ] Validate data migration, accessibility, packaging and hardware compatibility.
- [ ] Prepare a new major release once the replacement is ready.

The scope and order may change as prototypes are tested. Existing releases remain available during development.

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

Feedback on hardware coverage, native API integrations, interface design and performance is welcome. When proposing a feature, include the platform, hardware and expected behaviour where possible.

The [current implementation documentation](README.current.md) remains available for contributors working on existing code.

<sub>Transition artwork: [editable HyperFrames composition and render instructions](assets/branding/hyperframes/README.md).</sub>
