# Architecture proposal

Status: planning; only the minimal core and CLI compile targets are scaffolded.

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

The core owns platform-neutral metric definitions, discovery contracts, sampling coordination and immutable snapshots. Platform collectors implement the contracts; application composition selects the relevant platform implementation at compile time. Avoid core-to-collector dependency cycles. Analytics consumes snapshots and persists history independently. UI consumes snapshots directly; do not serialize telemetry through localhost.

Use monotonic time for sampling intervals and wall-clock time for display/history. Define units, device identity, provenance, capability status, freshness and errors before exposing a collector. Separate inventory refresh from high-frequency sampling; use bounded queues/backpressure, cancel work at shutdown, and cache expensive queries. No busy polling or per-frame sensor reads.

## Process and privilege model

Normal reads remain in-process. Only introduce a narrowly scoped helper for a demonstrated privilege or crash-isolation need, using authenticated local IPC and explicit permissions. A future plugin host may run out-of-process; no general network listener is required. Avoid unsafe code except at documented OS/FFI boundaries. Keep process termination, benchmark execution and other mutations opt-in and separate.

## Open decisions

Desktop toolkit and renderer, metric schema, collector trait shape, FFI mechanism, history schema, plugin protocol and exact performance budgets are intentionally undecided. Evaluate prototypes and real-device measurements before selecting dependencies or promising coverage.
