<p align="center"><img src="assets/branding/hardwaremon-logo.svg" width="128" alt="HardwareMon logo"></p>
<h1 align="center">HardwareMon · Rust rewrite</h1>
<p align="center">A local-first, system-native hardware monitor. Planning and early foundations.</p>

<p align="center"><img src="assets/branding/transition.gif" width="720" alt="Proposed transition to the Rust engine and native interfaces"></p>

> [!IMPORTANT]
> This is the experimental rewrite branch. The existing application and releases remain on [main](https://github.com/louisboii747/HardwareMon/tree/main). The core defines the telemetry model, the Linux collector provides CPU and memory readings, and the macOS collector provides CPU readings.

## Direction

Replace the desktop Python/FastAPI and Flutter stack with a shared Rust engine and a GPU-accelerated Rust desktop UI on Windows and Linux. Retain thin native SwiftUI interfaces on macOS and iOS, and Kotlin/Compose on Android. Local monitoring must not require an HTTP server, network connection or account.

The aim is lower overhead, better native hardware coverage and a responsive interface. These are goals, not measured improvements. Platform permissions and hardware limitations remain binding.

## Repository layout

| Path | Responsibility |
| --- | --- |
| `crates/core` | Shared engine and platform-neutral domain model |
| `crates/collectors` | Linux CPU and memory collection, macOS CPU collection |
| `crates/analytics` | History, aggregation and benchmarks (planned) |
| `crates/ffi` | Narrow native-language bindings (planned) |
| `apps/desktop` | Rust GPU UI for Windows and Linux (planned) |
| `apps/apple` | SwiftUI for macOS and iOS (planned) |
| `apps/android` | Kotlin/Compose (planned) |
| `apps/cli` | Linux and macOS telemetry CLI with text and JSON output |
| `packaging` | Platform distribution plans |
| `tests` | Cross-platform fixtures and integration testing plans |
| `docs` | Architecture, migration and roadmap |

The Cargo workspace includes the core, Linux and macOS collectors and development CLI.

## Development

Install stable Rust with edition 2024 support (Rust 1.85 or newer).
```sh
cargo check --workspace
cargo test --workspace
cargo run -p hardwaremon-cli -- --help
```
### Development telemetry CLI

On Linux or macOS, run these commands for a single snapshot, continuous text output or a JSON stream every 500 ms.

```sh
cargo run -q -p hardwaremon-cli
cargo run -q -p hardwaremon-cli -- --watch
cargo run -q -p hardwaremon-cli -- --json --interval-ms 500
```

Use `--json` alone for a single JSON record. The first snapshot shows stale CPU utilisation because the collector needs two observations. Watch mode reuses the collector and defaults to 1000 ms. A positive `--interval-ms` value enables watch mode. Stop with Ctrl+C.

Other operating systems support help and argument validation. Sampling exits with status 1 and a diagnostic on stderr. Invalid arguments exit with status 2. Individual unavailable metrics remain in the [output](docs/telemetry.md#development-cli-output) and do not cause a failure.

Read the [architecture](docs/architecture.md), [roadmap](docs/roadmap.md), [migration plan](docs/migration.md), and [telemetry coverage plan](docs/telemetry.md) before adding features.

## Current releases

[Download HardwareMon](https://github.com/louisboii747/HardwareMon/releases) · [Current documentation](https://github.com/louisboii747/HardwareMon/blob/main/README.current.md) · [Current privacy policy](https://github.com/louisboii747/HardwareMon/blob/main/PRIVACY.md)

The original implementation remains available in Git history and on main. Existing release workflows are deliberately absent here; do not distribute this branch as a production release.
