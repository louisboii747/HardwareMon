# Native collectors

Each OS gets a separate Rust crate when its first collector is implemented. Keep OS types, native libraries, permissions and any necessary unsafe calls within the platform boundary. Return normalized core readings, cache inventory and keep sampling independent of UI rendering.

The [Linux collector](linux/README.md) is the first registered collector crate and covers CPU and memory. The remaining platforms are planned.
