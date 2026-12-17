# HardwareMon rewrite

- Work incrementally; implement one small, reviewable milestone at a time.
- Treat main as the production implementation and this branch as experimental. Never merge or publish without explicit approval.
- Keep shared Rust code independent of UI frameworks, networking and platform-specific dependencies.
- Prefer safe Rust and direct documented OS interfaces. Isolate unavoidable unsafe code in platform collectors or FFI, document safety invariants, and avoid unnecessary privileges.
- Never invent sensor values. Distinguish unsupported, permission-denied, transient errors and stale readings from valid zero.
- Default to in-process telemetry and local storage. Do not introduce an HTTP listener, runtime subprocess, telemetry upload or account requirement for ordinary monitoring.
- Add tests with synthetic fixtures; do not assume a real sensor is present. Measure overhead before claiming performance improvements.
- Run cargo fmt --all -- --check, cargo check --workspace, cargo clippy --workspace --all-targets -- -D warnings and cargo test --workspace when Rust changes. Report checks that could not run.
- Keep documentation and actual implementation status aligned. Do not add frameworks, dependencies, workflows or platform SDKs until justified by the current milestone.

## Capability-aware interface

- The interface must adapt to the hardware, not the other way around. Build layouts from detected capabilities and available metrics rather than a fixed inventory of sensor cards.
- Hide unsupported metrics, empty cards and hardware-specific navigation sections with no meaningful supported content. Reflow the remaining content to use the space effectively; do not fill the normal UI with "Unavailable", "Unsupported", "N/A" or empty placeholders.
- Hide permission-restricted metrics by default; expose truthful reasons and optional remediation in a dedicated diagnostics or capability view, without automatically requesting elevated privileges.
- Distinguish a supported capability from the availability of an individual sample. Keep the layout stable through initial sampling, stale readings and transient failures; indicate freshness unobtrusively and never present an old reading as live. Do not hide valid zero or false values.
- Adapt to newly detected or removed devices and meaningful capability changes without rearranging the interface on every sample. Preserve stable device and metric identities.
- Preserve explicit availability states, units and timestamps in the backend and diagnostic outputs. Do not filter out unsupported readings at the collector boundary merely to simplify the GUI, invent substitute readings or infer permanent lack of support from a single failed sample.
- Keep capability and presentation policy testable independently of rendering. When implementing the frontend, test mixed-capability fixtures, entirely unsupported categories, valid zero values, transient failures, permission restrictions and device changes.
- Backend development remains the priority. Do not implement frontend or Pencil design changes solely to satisfy these rules before the frontend milestone.
