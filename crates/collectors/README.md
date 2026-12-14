# Native collectors (planned)

Each OS gets a separate Rust crate when its first collector is implemented. Keep OS types, unsafe calls, native libraries and permissions within the platform boundary. Expose normalized readings to the core. Sampling is independent of UI rendering; cache inventory and report unavailable metrics explicitly. No collector crate is registered yet.
