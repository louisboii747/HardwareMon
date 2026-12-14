# Architecture proposal

The core provides a platform-neutral telemetry model and immutable snapshots. The CLI is a minimal development entry point. Collector interfaces, sampling and application integration are planned.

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

The core owns platform-neutral metric definitions and immutable snapshots. Future platform collectors will implement core discovery and sampling contracts. Application composition will select the collector at compile time. Keep dependencies directed toward the core. Analytics will consume snapshots and persist history independently. The UI will consume snapshots directly in-process.

The telemetry model uses wall-clock timestamps for display and history. Use monotonic time for future sampling intervals. Define collector provenance and freshness policies before exposing a collector. Separate inventory refresh from high-frequency sampling, use bounded queues with backpressure, cancel work at shutdown, and cache expensive queries. Avoid busy polling and per-frame sensor reads.

## Process and privilege model

Normal reads remain in-process. Only introduce a narrowly scoped helper for a demonstrated privilege or crash-isolation need, using authenticated local IPC and explicit permissions. A future plugin host may run out-of-process; no general network listener is required. Avoid unsafe code except at documented OS/FFI boundaries. Keep process termination, benchmark execution and other mutations opt-in and separate.

## Open decisions

Desktop toolkit and renderer, the metric catalog, collector trait shape, FFI mechanism, history schema, plugin protocol and exact performance budgets are intentionally undecided. Evaluate prototypes and real-device measurements before selecting dependencies or promising coverage.
