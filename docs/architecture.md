# Architecture proposal

The core provides a platform-neutral telemetry model and immutable snapshots. The Linux collector returns these snapshots through a concrete sampling API. The CLI is a minimal development entry point.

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

The core owns platform-neutral telemetry types and immutable snapshots. The Linux collector depends on the core and owns its Linux file access, parsing and previous samples. A common discovery and sampling contract is open for future milestones. Application composition will select the collector at compile time. Analytics will consume snapshots and persist history independently. The UI will consume snapshots directly in-process.

The telemetry model uses wall-clock timestamps for display and history. The [Linux collector](../crates/collectors/linux/README.md) documents its sources and availability rules. The caller sets the sampling cadence and should use monotonic time for scheduled intervals. Future application integration should use bounded queues with backpressure, cancel work at shutdown and avoid per-frame sensor reads.

## Process and privilege model

Normal reads remain in-process. Only introduce a narrowly scoped helper for a demonstrated privilege or crash-isolation need, using authenticated local IPC and explicit permissions. A future plugin host may run out-of-process; no general network listener is required. Avoid unsafe code except at documented OS/FFI boundaries. Keep process termination, benchmark execution and other mutations opt-in and separate.

## Open decisions

Desktop toolkit and renderer, the metric catalog, collector trait shape, FFI mechanism, history schema, plugin protocol and exact performance budgets are intentionally undecided. Evaluate prototypes and real-device measurements before selecting dependencies or promising coverage.
