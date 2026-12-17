use hardwaremon_core::telemetry::{FiniteF64, MetricValue, Unavailability};

pub(crate) type Reading<T> = Result<T, Unavailability>;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Ticks {
    pub busy: [u32; 3],
    pub idle: u32,
}

#[derive(Debug, Default)]
pub(crate) struct Sampler(Option<Ticks>);

impl Sampler {
    pub fn utilisation(&mut self, sample: Reading<Ticks>) -> Reading<MetricValue> {
        let previous = self.0;
        self.0 = sample.ok();
        let current = sample?;
        let previous = previous.ok_or(Unavailability::Stale)?;
        let delta = |now: u32, then| {
            now.checked_sub(then)
                .map(u64::from)
                .ok_or(Unavailability::CollectionFailed)
        };
        let mut busy = 0;
        for (now, then) in current.busy.into_iter().zip(previous.busy) {
            busy += delta(now, then)?;
        }
        let total = busy + delta(current.idle, previous.idle)?;
        if total == 0 {
            return Err(Unavailability::Stale);
        }
        FiniteF64::new(100.0 * busy as f64 / total as f64)
            .map(MetricValue::Percent)
            .ok_or(Unavailability::CollectionFailed)
    }
}

#[cfg(test)]
mod tests;
