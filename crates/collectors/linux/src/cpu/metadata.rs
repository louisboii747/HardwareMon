use std::collections::BTreeSet;
use std::path::Path;

use hardwaremon_core::telemetry::Unavailability;

use crate::collector::{Reading, read_text};

#[derive(Debug)]
pub struct CpuMetadata {
    model: Reading<Box<str>>,
    vendor: Reading<Box<str>>,
}

impl CpuMetadata {
    pub(crate) fn read(contents: Reading<&str>) -> Self {
        let text = match contents {
            Ok(text) => text,
            Err(reason) => {
                return Self {
                    model: Err(reason),
                    vendor: Err(reason),
                };
            }
        };
        Self {
            model: first_field(text, &["model name", "cpu model", "Processor", "CPU part"]),
            vendor: first_field(text, &["vendor_id", "vendor", "CPU implementer"]),
        }
    }

    pub fn model(&self) -> Result<&str, Unavailability> {
        self.model.as_deref().map_err(|&reason| reason)
    }

    pub fn vendor(&self) -> Result<&str, Unavailability> {
        self.vendor.as_deref().map_err(|&reason| reason)
    }

    pub fn architecture(&self) -> &'static str {
        std::env::consts::ARCH
    }
}

fn first_field(text: &str, keys: &[&str]) -> Reading<Box<str>> {
    let mut found_empty = false;
    for key in keys {
        for (name, value) in text.lines().filter_map(|line| line.split_once(':')) {
            if name.trim() == *key {
                let value = value.trim();
                if !value.is_empty() {
                    return Ok(value.into());
                }
                found_empty = true;
            }
        }
    }
    Err(if found_empty {
        Unavailability::CollectionFailed
    } else {
        Unavailability::Unsupported
    })
}

pub(super) fn physical_cores(
    cpu_root: &Path,
    ids: impl Iterator<Item = u32>,
    buffer: &mut String,
) -> Reading<u64> {
    let mut cores = BTreeSet::new();
    for id in ids {
        let mut path = cpu_root.join(format!("cpu{id}/topology/physical_package_id"));
        let package = read_text(&path, buffer)?
            .trim()
            .parse::<i32>()
            .map_err(|_| Unavailability::CollectionFailed)?;
        if package < 0 {
            return Err(Unavailability::Unsupported);
        }

        path.set_file_name("core_cpus_list");
        let siblings = match read_text(&path, buffer) {
            Err(Unavailability::Unsupported) => {
                path.set_file_name("thread_siblings_list");
                read_text(&path, buffer)?
            }
            result => result?,
        };
        cores.insert(first_sibling(siblings.trim(), id)?);
    }
    Ok(cores.len() as u64)
}

fn first_sibling(list: &str, id: u32) -> Reading<u32> {
    let invalid = Unavailability::CollectionFailed;
    let mut first = None;
    let mut previous_end = None;
    let mut contains_id = false;
    for segment in list.split(',') {
        let (start, end) = segment.split_once('-').unwrap_or((segment, segment));
        let start = start.parse::<u32>().map_err(|_| invalid)?;
        let end = end.parse::<u32>().map_err(|_| invalid)?;
        if start > end || previous_end.is_some_and(|previous| previous >= start) {
            return Err(invalid);
        }
        first.get_or_insert(start);
        previous_end = Some(end);
        contains_id |= (start..=end).contains(&id);
    }
    first.filter(|_| contains_id).ok_or(invalid)
}
