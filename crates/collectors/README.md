# Native collectors

Each OS gets a separate Rust crate when its first collector is implemented. Keep OS types, native libraries, permissions and any necessary unsafe calls within the platform boundary. Return normalized core readings, cache inventory and keep sampling independent of UI rendering.

The [Linux collector](linux/README.md) covers CPU and memory. The [macOS collector](macos/README.md) covers CPU metadata, counts and aggregate utilisation. The remaining platforms are planned.
