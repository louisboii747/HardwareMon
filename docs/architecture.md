# Architecture proposal

The core provides a platform-neutral telemetry model and immutable snapshots. The development CLI samples the Linux or macOS collector in-process through a concrete sampling API.

```mermaid
flowchart TD
    D[Rust desktop UI] --> E[Shared Rust engine]
    A[SwiftUI / Kotlin Compose] --> F[Native bindings]
    F --> E
    C[Developer CLI] --> E
    E --> P[Platform-selected collectors]
    E --> H[Local analytics and history]
    P --> O[OS APIs and vendor libraries]
```

## Boundaries

The core owns platform-neutral telemetry types and immutable snapshots. Each collector depends on the core and owns its OS access, parsing and previous samples. A common discovery and sampling contract is open for future milestones. The CLI selects the collector at compile time and owns argument parsing, scheduling, shutdown and output formatting. Analytics will consume snapshots and persist history independently. The UI will consume snapshots directly in-process.

The telemetry model uses wall-clock timestamps for display and history. The [Linux](../crates/collectors/linux/README.md) and [macOS](../crates/collectors/macos/README.md) collectors document their sources and availability rules. The CLI uses a monotonic clock and subtracts sampling and output time from each interval. If a sample overruns, the next starts immediately. Slow output applies backpressure without queuing snapshots. A termination signal wakes the interval wait so the CLI can exit after flushing the current snapshot. Future application integration should use bounded queues with backpressure, cancel work at shutdown and avoid per-frame sensor reads.

## Process and privilege model

Normal reads remain in-process. Only introduce a narrowly scoped helper for a demonstrated privilege or crash-isolation need, using authenticated local IPC and explicit permissions. A future plugin host may run out-of-process; no general network listener is required. Avoid unsafe code except at documented OS/FFI boundaries. Keep process termination, benchmark execution and other mutations opt-in and separate.

## Open decisions

Desktop toolkit and renderer, the metric catalog, collector trait shape, FFI mechanism, history schema, plugin protocol and exact performance budgets are intentionally undecided. Evaluate prototypes and real-device measurements before selecting dependencies or promising coverage.
