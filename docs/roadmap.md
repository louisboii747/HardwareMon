# Rewrite roadmap

Each milestone should be a small, testable change. No dates or performance claims are committed.

- [ ] Validate workspace on Windows, Linux and macOS; establish baseline measurements for the existing app.
- [x] Define typed metric model, capability states, units, timestamps, immutable snapshots and fixtures.
- [x] Implement first read-only Linux collector (CPU and memory) with parser tests and verify against OS tools.
- [x] Connect the development CLI to Linux telemetry with continuous sampling and JSON output.
- [x] Collect macOS CPU metadata, core counts and aggregate utilisation in the CLI.
- [ ] Add macOS memory and per-CPU readings and implement Windows collection; expand inventory and sensor coverage with permission-aware tests.
- [ ] Prototype GPU desktop UI; measure startup, idle resource usage and frame pacing before selecting toolkit.
- [ ] Define FFI boundaries and prototype native Apple and Android app integration.
- [ ] Restore history, sessions, process views, benchmarks, gaming workflows, plugins and other production features incrementally.
- [ ] Verify migration, accessibility, privacy, packaging and hardware compatibility; only then consider a major release.

Backend development takes priority. Frontend implementation and Pen.dev design work are paused until the backend is sufficiently mature.
