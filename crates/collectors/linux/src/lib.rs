#![forbid(unsafe_code)]

#[cfg(any(target_os = "linux", test))]
mod collector;
#[cfg(any(target_os = "linux", test))]
mod cpu;
#[cfg(any(target_os = "linux", test))]
mod memory;
#[cfg(test)]
mod tests;

#[cfg(target_os = "linux")]
pub use collector::LinuxCollector;
#[cfg(target_os = "linux")]
pub use cpu::CpuMetadata;
