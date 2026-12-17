#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Duration;

#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod output;

const HELP: &str = "HardwareMon telemetry
Usage: hardwaremon-cli [--json] [--watch] [--interval-ms MS]

By default, print one snapshot. CPU utilisation needs a second sample.
  --json             Write one JSON object per line
  --watch            Sample continuously until Ctrl+C (default 1000 ms)
  --interval-ms MS   Set a positive sampling interval and enable watch mode
  -h, --help         Show this help";

#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    json: bool,
    interval: Option<Duration>,
}

fn parse(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<Option<Options>, String> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-h" | "--help") => return Ok(None),
            Some("--json") => options.json = true,
            Some("--watch") => {
                options.interval.get_or_insert(Duration::from_secs(1));
            }
            Some("--interval-ms") => {
                let ms = args.next()
                    .and_then(|s| s.to_str()?.parse::<std::num::NonZeroU32>().ok())
                    .ok_or("--interval-ms requires a positive integer in milliseconds (1..=4294967295)")?;
                options.interval = Some(Duration::from_millis(ms.get().into()));
            }
            _ => return Err(format!("unknown argument {arg:?}")),
        }
    }
    Ok(Some(options))
}

fn main() -> ExitCode {
    let result = match parse(std::env::args_os().skip(1)) {
        Ok(Some(options)) => run(options),
        Ok(None) => writeln!(io::stdout().lock(), "{HELP}"),
        Err(error) => {
            eprintln!("{error}\n{HELP}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("HardwareMon: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn run(_: Options) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        format!(
            "telemetry is unsupported on {}. Only Linux and macOS are currently supported.",
            std::env::consts::OS
        ),
    ))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn run(options: Options) -> io::Result<()> {
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Instant;

    let (stop, stopped) = mpsc::sync_channel(1);
    if options.interval.is_some() {
        ctrlc::set_handler(move || {
            let _ = stop.try_send(());
        })
        .map_err(io::Error::other)?;
    }
    #[cfg(target_os = "linux")]
    let mut collector = hardwaremon_linux::LinuxCollector::new();
    #[cfg(target_os = "macos")]
    let mut collector = hardwaremon_macos::MacosCollector::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    loop {
        let start = Instant::now();
        let snapshot = collector.sample();
        let cpu = collector.cpu_metadata();
        let metadata = output::Cpu {
            model: cpu.model(),
            vendor: cpu.vendor(),
            architecture: cpu.architecture(),
        };
        if options.json {
            output::json(&mut out, metadata, &snapshot)?;
        } else {
            output::human(&mut out, metadata, &snapshot)?;
        }
        out.flush()?;
        let Some(interval) = options.interval else {
            break;
        };
        let remaining = interval.saturating_sub(start.elapsed());
        if stopped.recv_timeout(remaining) != Err(RecvTimeoutError::Timeout) {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
