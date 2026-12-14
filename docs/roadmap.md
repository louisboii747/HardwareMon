# Rewrite roadmap

Each milestone should be a small, testable change. No dates or performance claims are committed.

- [ ] Validate workspace on Windows, Linux and macOS; establish baseline measurements for the existing app.
- [ ] Define typed metric model, capability states, units, timestamps and fixtures.
- [ ] Implement first read-only Linux collector (CPU and memory) with parser tests and verify against OS tools.
- [ ] Implement Windows and macOS equivalents; expand inventory and sensor coverage with permission-aware tests.
- [ ] Prototype GPU desktop UI; measure startup, idle resource usage and frame pacing before selecting toolkit.
- [ ] Define FFI boundaries and prototype native Apple and Android app integration.
- [ ] Restore history, sessions, process views, benchmarks, gaming workflows, plugins and other production features incrementally.
- [ ] Verify migration, accessibility, privacy, packaging and hardware compatibility; only then consider a major release.

The next coding task after the scaffold is validated is the metric model. Do not implement all collectors or select a UI framework in one change.
