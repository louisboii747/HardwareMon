use std::path::Path;

use hardwaremon_core::telemetry::{FiniteF64, MeasurementUnit, MetricValue, Unavailability};

use crate::collector::{Reading, Sample, percentage, read_text};

mod metadata;

pub use metadata::CpuMetadata;

#[derive(Debug, Default)]
pub(crate) struct CpuSampler {
    total: Option<CpuTicks>,
    previous: Vec<CpuSample>,
    current: Vec<CpuSample>,
    physical_cores: Option<Reading<u64>>,
}

type CpuSample = (u32, Reading<CpuTicks>);

impl CpuSampler {
    pub(crate) fn last_core_count(&self) -> usize {
        self.previous.len()
    }

    pub(crate) fn collect(
        &mut self,
        proc_root: &Path,
        cpu_root: &Path,
        buffer: &mut String,
        sample: &mut Sample,
    ) {
        self.current.clear();
        let (total, physical, logical) = match read_text(&proc_root.join("stat"), buffer) {
            Ok(stat) => {
                let total = parse_stat(stat, &mut self.current);
                let (physical, logical) = self.core_counts(cpu_root, buffer);
                (total, physical, logical)
            }
            Err(reason) => {
                self.current
                    .extend(self.previous.iter().map(|&(id, _)| (id, Err(reason))));
                (Err(reason), Err(reason), Err(reason))
            }
        };

        sample.record(
            "cpu",
            "cpu.utilisation",
            MeasurementUnit::Percent,
            total.and_then(|ticks| ticks.utilisation_since(self.total)),
        );
        self.total = total.ok();
        for (key, count) in [
            ("cpu.logical_cores", logical),
            ("cpu.physical_cores", physical),
        ] {
            sample.record(
                "cpu",
                key,
                MeasurementUnit::Count,
                count.map(MetricValue::Count),
            );
        }

        for &(id, current) in &self.current {
            let device = format!("cpu/{id}");
            let previous = self
                .previous
                .binary_search_by_key(&id, |&(id, _)| id)
                .ok()
                .and_then(|position| self.previous[position].1.ok());
            sample.record(
                &device,
                "cpu.utilisation",
                MeasurementUnit::Percent,
                current.and_then(|ticks| ticks.utilisation_since(previous)),
            );
            sample.record(
                &device,
                "cpu.frequency",
                MeasurementUnit::Hertz,
                frequency(cpu_root, id, buffer),
            );
        }
        std::mem::swap(&mut self.current, &mut self.previous);
    }

    fn core_counts(
        &mut self,
        cpu_root: &Path,
        buffer: &mut String,
    ) -> (Reading<u64>, Reading<u64>) {
        if self.current.is_empty() {
            self.physical_cores = None;
            return (
                Err(Unavailability::Unsupported),
                Err(Unavailability::Unsupported),
            );
        }
        let ids = self.current.iter().map(|&(id, _)| id);
        if !ids.clone().eq(self.previous.iter().map(|&(id, _)| id)) {
            self.physical_cores = None;
        }
        let physical = *self
            .physical_cores
            .get_or_insert_with(|| metadata::physical_cores(cpu_root, ids, buffer));
        if physical == Err(Unavailability::CollectionFailed) {
            self.physical_cores = None;
        }
        (physical, Ok(self.current.len() as u64))
    }
}

#[derive(Debug, Clone, Copy)]
struct CpuTicks {
    fields: [u64; 8],
    count: usize,
}

impl CpuTicks {
    fn parse(values: impl Iterator<Item = impl AsRef<str>>) -> Reading<Self> {
        let mut fields = [0; 8];
        let mut count = 0;
        for (field, value) in fields.iter_mut().zip(values) {
            *field = value
                .as_ref()
                .parse()
                .map_err(|_| Unavailability::CollectionFailed)?;
            count += 1;
        }
        if count < 4 {
            return Err(Unavailability::CollectionFailed);
        }
        Ok(Self { fields, count })
    }

    fn utilisation_since(self, previous: Option<Self>) -> Reading<MetricValue> {
        let previous = previous.ok_or(Unavailability::Stale)?;
        if self.count != previous.count {
            return Err(Unavailability::CollectionFailed);
        }

        let mut total = 0u64;
        let mut idle = 0;
        for (index, (current, previous)) in self.fields.into_iter().zip(previous.fields).enumerate()
        {
            let delta = current
                .checked_sub(previous)
                .ok_or(Unavailability::CollectionFailed)?;
            total = total
                .checked_add(delta)
                .ok_or(Unavailability::CollectionFailed)?;
            if matches!(index, 3 | 4) {
                idle += delta;
            }
        }
        if total == 0 {
            return Err(Unavailability::Stale);
        }
        percentage(total - idle, total)
    }
}

fn parse_stat(stat: &str, cores: &mut Vec<CpuSample>) -> Reading<CpuTicks> {
    let mut total = None;
    for line in stat.lines() {
        let mut fields = line.split_ascii_whitespace();
        let Some(label) = fields.next().and_then(|label| label.strip_prefix("cpu")) else {
            break;
        };
        if label.is_empty() {
            let ticks = CpuTicks::parse(fields);
            total = Some(if total.is_none() {
                ticks
            } else {
                Err(Unavailability::CollectionFailed)
            });
        } else if let Ok(id) = label.parse::<u32>() {
            cores.push((id, CpuTicks::parse(fields)));
        }
    }
    cores.sort_unstable_by_key(|&(id, _)| id);
    cores.dedup_by(|duplicate, kept| {
        if duplicate.0 == kept.0 {
            kept.1 = Err(Unavailability::CollectionFailed);
            true
        } else {
            false
        }
    });
    total.unwrap_or(Err(Unavailability::CollectionFailed))
}

fn frequency(cpu_root: &Path, id: u32, buffer: &mut String) -> Reading<MetricValue> {
    let mut path = cpu_root.join(format!("cpu{id}/cpufreq/cpuinfo_cur_freq"));
    let hardware = read_text(&path, buffer).and_then(parse_frequency);
    match hardware {
        Ok(frequency) => Ok(frequency),
        Err(reason) => {
            path.set_file_name("scaling_cur_freq");
            match read_text(&path, buffer).and_then(parse_frequency) {
                Err(Unavailability::Unsupported) => Err(reason),
                scaling => scaling,
            }
        }
    }
}

fn parse_frequency(text: &str) -> Reading<MetricValue> {
    text.trim()
        .parse::<u64>()
        .ok()
        .filter(|&khz| khz > 0)
        .and_then(|khz| khz.checked_mul(1000))
        .and_then(|hz| FiniteF64::new(hz as f64))
        .map(MetricValue::Hertz)
        .ok_or(Unavailability::CollectionFailed)
}
