# Native bindings (planned)

Expose a small versioned interface for Swift and Kotlin. Evaluate C ABI/UniFFI/JNI approaches before selection. Define ownership, cancellation, errors, thread safety and snapshot lifetimes; never expose borrowed Rust memory across an unmanaged boundary.
