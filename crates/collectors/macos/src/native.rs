use std::ffi::CStr;
use std::{io, ptr};

use hardwaremon_core::telemetry::Unavailability::{
    CollectionFailed, PermissionDenied, Unsupported,
};

use crate::cpu::{Reading, Ticks};

fn sysctl<'a>(name: &CStr, buffer: &'a mut [u8]) -> Reading<&'a [u8]> {
    let mut len = buffer.len();
    // SAFETY: The name is terminated, the writable slice covers len bytes and no input is supplied.
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            &mut len,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return Err(match io::Error::last_os_error().raw_os_error() {
            Some(libc::ENOENT | libc::ENOTSUP) => Unsupported,
            Some(libc::EPERM | libc::EACCES) => PermissionDenied,
            _ => CollectionFailed,
        });
    }
    buffer.get(..len).ok_or(CollectionFailed)
}

pub fn text(name: &CStr) -> Reading<Box<str>> {
    parse_text(sysctl(name, &mut [0; 256])?)
}

fn parse_text(bytes: &[u8]) -> Reading<Box<str>> {
    CStr::from_bytes_with_nul(bytes)
        .ok()
        .and_then(|s| s.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Box::from)
        .ok_or(CollectionFailed)
}

pub fn count(name: &CStr) -> Reading<u64> {
    parse_count(sysctl(name, &mut [0; 4])?)
}

fn parse_count(bytes: &[u8]) -> Reading<u64> {
    let count = i32::from_ne_bytes(bytes.try_into().map_err(|_| CollectionFailed)?);
    if count <= 0 {
        return Err(CollectionFailed);
    }
    Ok(count as u64)
}

pub fn ticks() -> Reading<Ticks> {
    let mut info = libc::host_cpu_load_info { cpu_ticks: [0; 4] };
    let mut count = libc::HOST_CPU_LOAD_INFO_COUNT;
    // SAFETY: The aligned output matches the flavor and count in integer_t units.
    // The acquired host send right is released exactly once in the current task.
    let status = unsafe {
        let host = mach2::mach_init::mach_host_self();
        let result = libc::host_statistics(
            host,
            libc::HOST_CPU_LOAD_INFO,
            ptr::from_mut(&mut info).cast(),
            &mut count,
        );
        mach2::mach_port::mach_port_deallocate(mach2::traps::mach_task_self(), host);
        result
    };
    match status {
        libc::KERN_SUCCESS if count == libc::HOST_CPU_LOAD_INFO_COUNT => {
            let ticks = info.cpu_ticks;
            Ok(Ticks {
                busy: [
                    ticks[libc::CPU_STATE_USER as usize],
                    ticks[libc::CPU_STATE_SYSTEM as usize],
                    ticks[libc::CPU_STATE_NICE as usize],
                ],
                idle: ticks[libc::CPU_STATE_IDLE as usize],
            })
        }
        libc::KERN_NO_ACCESS | libc::KERN_PROTECTION_FAILURE => Err(PermissionDenied),
        libc::KERN_NOT_SUPPORTED => Err(Unsupported),
        _ => Err(CollectionFailed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_malformed_metadata_and_invalid_counts() {
        assert_eq!(parse_text(b"  CPU  \0").as_deref(), Ok("CPU"));
        for invalid in [b" \0".as_slice(), b"CPU", b"\xff\0", b"a\0b\0"] {
            assert_eq!(parse_text(invalid), Err(CollectionFailed));
        }
        assert_eq!(parse_count(&8_i32.to_ne_bytes()), Ok(8));
        assert_eq!(parse_count(&[1]), Err(CollectionFailed));
        assert_eq!(parse_count(&[0; 4]), Err(CollectionFailed));
        assert_eq!(parse_count(&(-1_i32).to_ne_bytes()), Err(CollectionFailed));
    }
}
