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
