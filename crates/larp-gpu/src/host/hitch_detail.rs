//! Optional breakdown of a long frame's submissions. With
//! `LARP_LOG_HITCH_DETAIL` on, every submission samples the time in its phases
//! between presents. A present interval above [`crate::laps::STUTTER_US`] logs
//! the totals since the previous one.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Totals {
    phases: [AtomicU64; 5],
    synchronous_us: AtomicU64,
    relay_us: [AtomicU64; 12],
}

pub(super) struct Sample {
    pub phases: [f64; 5],
    pub synchronous_ms: f64,
    pub relay_ms: f64,
    pub largest_reason: &'static str,
    pub largest_ms: f64,
}

/// The switch for [`enabled`], read once.
const HITCH_DETAIL: &str = "LARP_LOG_HITCH_DETAIL";

pub(super) fn enabled() -> Option<&'static Totals> {
    static DETAIL: OnceLock<Option<Totals>> = OnceLock::new();
    DETAIL
        .get_or_init(|| larp_core::switch::on(HITCH_DETAIL).then(Totals::default))
        .as_ref()
}

impl Totals {
    pub(super) fn locked(&self, elapsed: Duration) {
        self.add(0, elapsed);
    }

    // Each mark carries the cumulative relay wait made on this thread up to
    // it. Those waits count in relay_ms, so subtract what fell in each phase
    // from that phase's time.
    pub(super) fn preparation(
        &self,
        (start, waited_start): (Instant, Duration),
        (setup, waited_setup): (Instant, Duration),
        (refresh, waited_refresh): (Instant, Duration),
        (ready, waited_ready): (Instant, Duration),
    ) {
        let waited_setup = waited_setup.saturating_sub(waited_start);
        let waited_refresh = waited_refresh.saturating_sub(waited_start);
        let waited_ready = waited_ready.saturating_sub(waited_start);
        self.add(1, (setup - start).saturating_sub(waited_setup));
        self.add(2, (refresh - setup).saturating_sub(waited_refresh.saturating_sub(waited_setup)));
        self.add(3, (ready - refresh).saturating_sub(waited_ready.saturating_sub(waited_refresh)));
    }

    // Time on the CPU from preparation through the asynchronous queue call.
    pub(super) fn sent(&self, elapsed: Duration) {
        self.add(4, elapsed);
    }

    fn add(&self, slot: usize, elapsed: Duration) {
        self.phases[slot].fetch_add(elapsed.as_nanos() as u64, Ordering::Relaxed);
    }

    // The synchronous submission's wait includes the waits for outstanding
    // flights. Reuse the submission timer, not GPU timestamps.
    pub(super) fn synchronous(&self, us: u64) {
        self.synchronous_us.fetch_add(us, Ordering::Relaxed);
    }

    pub(super) fn relay(&self, why: usize, us: u64) {
        self.relay_us.get(why).unwrap_or(&self.relay_us[0]).fetch_add(us, Ordering::Relaxed);
    }

    pub(super) fn take(&self) -> Sample {
        let waits = self.relay_us.each_ref().map(|v| v.swap(0, Ordering::Relaxed));
        let (why, &largest) = waits.iter().enumerate().max_by_key(|(_, us)| **us).unwrap();
        let reason = match why {
            _ if largest == 0 => "none",
            super::WHY_SYNC => "sync",
            super::WHY_POOL => "pool",
            super::WHY_VALUE => "memory_value",
            super::WHY_STALE => "stale",
            super::WHY_READ => "read",
            super::WHY_RUN => "step",
            super::WHY_MOST => "list_limit",
            super::WHY_REBIND => "rebind",
            super::WHY_FENCE => "fence",
            super::WHY_RESULTS => "results",
            _ => "other",
        };
        Sample {
            phases: self.phases.each_ref().map(|v| v.swap(0, Ordering::Relaxed) as f64 / 1e6),
            synchronous_ms: self.synchronous_us.swap(0, Ordering::Relaxed) as f64 / 1e3,
            relay_ms: waits.iter().map(|&v| v as f64).sum::<f64>() / 1e3,
            largest_reason: reason,
            largest_ms: largest as f64 / 1e3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_wait_sources_per_interval_and_rank_accumulated_reasons() {
        let totals = Totals::default();
        totals.synchronous(1_250);
        totals.relay(super::super::WHY_READ, 700);
        totals.relay(super::super::WHY_MOST, 1_000);
        totals.relay(super::super::WHY_READ, 800);
        let sample = totals.take();
        assert_eq!((sample.synchronous_ms, sample.relay_ms), (1.25, 2.5));
        assert_eq!((sample.largest_reason, sample.largest_ms), ("read", 1.5));
        let empty = totals.take();
        assert_eq!((empty.synchronous_ms, empty.relay_ms, empty.largest_reason), (0., 0., "none"));
        totals.relay(usize::MAX, 1_000);
        assert_eq!(totals.take().largest_reason, "other");
    }

    #[test]
    fn separate_lock_and_queue_and_exclude_each_async_wait_once() {
        let sample = Totals::default();
        let start = (Instant::now(), Duration::ZERO);
        let ms = Duration::from_millis;
        let setup = (start.0 + ms(10), ms(2));
        let refresh = (start.0 + ms(30), ms(6));
        let ready = (start.0 + ms(34), ms(6));
        sample.locked(ms(5));
        sample.preparation(start, setup, refresh, ready);
        sample.sent(ms(6));
        assert_eq!(sample.take().phases, [5., 8., 16., 4., 6.]);
        assert_eq!(sample.take().phases, [0.; 5]);
        sample.preparation(start, (setup.0, ms(0)), (refresh.0, ms(0)), (ready.0, ms(0)));
        sample.preparation(start, setup, refresh, ready);
        assert_eq!(sample.take().phases, [0., 18., 36., 8., 0.]);
    }
}
