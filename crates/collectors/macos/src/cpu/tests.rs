use super::*;
use Unavailability::{CollectionFailed, PermissionDenied, Stale};

fn ticks(busy: [u32; 3], idle: u32) -> Reading<Ticks> {
    Ok(Ticks { busy, idle })
}

fn percent(value: f64) -> Reading<MetricValue> {
    Ok(MetricValue::Percent(FiniteF64::new(value).unwrap()))
}

#[test]
fn uses_consecutive_deltas_including_nice_and_preserves_zero() {
    let mut cpu = Sampler::default();
    let first = ticks([10, 20, 5], 100);
    assert_eq!(cpu.utilisation(first), Err(Stale));
    assert_eq!(cpu.utilisation(first), Err(Stale));
    assert_eq!(cpu.utilisation(ticks([11, 22, 6], 112)), percent(25.0));
    assert_eq!(cpu.utilisation(ticks([11, 22, 6], 113)), percent(0.0));
    assert_eq!(cpu.utilisation(ticks([11, 22, 7], 113)), percent(100.0));
}

#[test]
fn regression_in_one_state_invalidates_only_that_interval() {
    let mut cpu = Sampler::default();
    assert_eq!(cpu.utilisation(ticks([4, 3, 2], 8)), Err(Stale));
    assert_eq!(cpu.utilisation(ticks([3, 9, 2], 10)), Err(CollectionFailed));
    assert_eq!(cpu.utilisation(ticks([4, 9, 2], 11)), percent(50.0));
    assert_eq!(cpu.utilisation(ticks([7, 9, 2], 10)), Err(CollectionFailed));
}

#[test]
fn missing_sample_breaks_continuity() {
    let mut cpu = Sampler::default();
    assert_eq!(cpu.utilisation(ticks([1; 3], 1)), Err(Stale));
    assert_eq!(
        cpu.utilisation(Err(PermissionDenied)),
        Err(PermissionDenied)
    );
    assert_eq!(cpu.utilisation(ticks([2; 3], 2)), Err(Stale));
    assert_eq!(
        cpu.utilisation(ticks([u32::MAX; 3], u32::MAX)),
        percent(75.0)
    );
}
