#![deny(unsafe_code)]

#[cfg(target_os = "macos")]
mod collector;
#[cfg(any(target_os = "macos", test))]
mod cpu;
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod native;

#[cfg(target_os = "macos")]
pub use collector::{CpuMetadata, MacosCollector};
