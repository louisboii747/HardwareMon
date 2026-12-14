<p align="center"><img src="assets/branding/hardwaremon-logo.svg" width="128" alt="HardwareMon logo"></p>
<h1 align="center">HardwareMon · Rust rewrite</h1>
<p align="center">A local-first, system-native hardware monitor. Planning and early foundations.</p>

<p align="center"><img src="assets/branding/transition.gif" width="720" alt="Proposed transition to the Rust engine and native interfaces"></p>

> [!IMPORTANT]
> This is the experimental rewrite branch. The existing application and releases remain on [main](https://github.com/louisboii747/HardwareMon/tree/main). The core defines the telemetry model, and the Linux collector provides CPU and memory readings.

## Direction

Replace the desktop Python/FastAPI and Flutter stack with a shared Rust engine and a GPU-accelerated Rust desktop UI on Windows and Linux. Retain thin native SwiftUI interfaces on macOS and iOS, and Kotlin/Compose on Android. Local monitoring must not require an HTTP server, network connection or account.

The aim is lower overhead, better native hardware coverage and a responsive interface. These are goals, not measured improvements. Platform permissions and hardware limitations remain binding.

## Repository layout

| Path | Responsibility |
| --- | --- |
| `crates/core` | Shared engine and platform-neutral domain model |
| `crates/collectors` | Native Linux CPU and memory collection and plans for other platforms |
| `crates/analytics` | History, aggregation and benchmarks (planned) |
| `crates/ffi` | Narrow native-language bindings (planned) |
| `apps/desktop` | Rust GPU UI for Windows and Linux (planned) |
| `apps/apple` | SwiftUI for macOS and iOS (planned) |
| `apps/android` | Kotlin/Compose (planned) |
| `apps/cli` | Minimal development entry point |
| `packaging` | Platform distribution plans |
| `tests` | Cross-platform fixtures and integration testing plans |
| `docs` | Architecture, migration and roadmap |

The Cargo workspace includes the core, Linux collector and development CLI.

## Development

Install stable Rust with edition 2024 support (Rust 1.85 or newer).
```sh
cargo check --workspace
cargo test --workspace
cargo run -p hardwaremon-cli
```
The CLI prints the project name. The [Linux collector](crates/collectors/linux/README.md) exposes a library API for sampling.

Read the [architecture](docs/architecture.md), [roadmap](docs/roadmap.md), [migration plan](docs/migration.md), and [telemetry coverage plan](docs/telemetry.md) before adding features.

## Current releases

[Download HardwareMon](https://github.com/louisboii747/HardwareMon/releases) · [Current documentation](https://github.com/louisboii747/HardwareMon/blob/main/README.current.md) · [Current privacy policy](https://github.com/louisboii747/HardwareMon/blob/main/PRIVACY.md)

The original implementation remains available in Git history and on main. Existing release workflows are deliberately absent here; do not distribute this branch as a production release.
