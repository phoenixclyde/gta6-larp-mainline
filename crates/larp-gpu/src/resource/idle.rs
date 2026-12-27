//! Optional WDDM priority hints for idle, individually committed host copies
//! of read-only title textures (`LARP_RESIDENCY_IDLE_LOW`, opt-in, off by
//! default).
//!
//! A committed host copy the title has only read is lowered to
//! `D3D12_RESIDENCY_PRIORITY_LOW` once it has gone [`IDLE_MS`] without a
//! use, so WDDM moves it to the PC's memory before the targets and buffers
//! `crate::residency` tags, and back to `D3D12_RESIDENCY_PRIORITY_NORMAL` on
//! its next use. Recording threads only stamp uses and queue restores; the
//! frame thread is the only writer of device priorities.
//!
//! Adapted from VODKA `04ae51c` (GPL-3.0-or-later).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESIDENCY_PRIORITY, D3D12_RESIDENCY_PRIORITY_LOW, D3D12_RESIDENCY_PRIORITY_NORMAL,
    ID3D12Device1, ID3D12Pageable,
};
use windows::core::Interface;

use super::HostTexture;

const IDLE_MS: u64 = 60_000;
const SWEEP_MS: u64 = 5_000;
const BATCH: usize = 512;

/// Whether idle read-only title textures are lowered
/// (`LARP_RESIDENCY_IDLE_LOW`, opt-in: `1` turns it on; off unless
/// `LARP_RESIDENCY_PRIORITY` is on too).
#[inline]
pub(crate) fn idle_low() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = crate::residency::enabled()
            && larp_core::switch::exact_on("LARP_RESIDENCY_IDLE_LOW", "1");
        tracing::info!(on, "residency: idle read-only textures lowered (LARP_RESIDENCY_IDLE_LOW)");
        on
    })
}

/// Whether a host copy may receive the idle hint: made with
/// `CreateCommittedResource3` for a title texture the title only reads (no
/// render-target, depth or unordered-access flag; the same classification
/// as `crate::residency::for_texture_flags`), not the layer's own.
pub(super) fn eligible(committed: bool, flags: u32, rest: Option<u32>) -> bool {
    committed && crate::residency::for_texture_flags(flags).is_none() && rest.is_none()
}

static RAISE: Mutex<VecDeque<Weak<HostTexture>>> = Mutex::new(VecDeque::new());
static RAISE_PENDING: AtomicBool = AtomicBool::new(false);
static LOWERED: AtomicU64 = AtomicU64::new(0);
static RAISED: AtomicU64 = AtomicU64::new(0);
static MAX_US: AtomicU64 = AtomicU64::new(0);

/// Host copies lowered, host copies restored, and the longest
/// `SetResidencyPriority` call in microseconds.
#[cfg(any(feature = "diagnostics", test))]
pub(crate) fn priority_counts() -> [u64; 3] {
    [
        LOWERED.load(Relaxed),
        RAISED.load(Relaxed),
        MAX_US.load(Relaxed),
    ]
}

// Milliseconds on the host's coarse clock, taken on recording threads from
// the low half of [`crate::host::moment`] without its frame count.
fn now_ms() -> u64 {
    (crate::host::moment() & 0xffff_ffff) * 100
}

impl HostTexture {
    /// Notes that a list is about to use the host copy: stamps the moment
    /// and, if its priority was lowered, queues its restore for the frame
    /// thread. Does nothing unless opted in and [`HostTexture::idle_ok`].
    #[inline]
    pub(crate) fn note_drawn(self: &Arc<Self>) {
        if !self.idle_ok || !idle_low() {
            return;
        }
        let now = now_ms();
        if self.drawn.load(Relaxed) < now {
            self.drawn.fetch_max(now, SeqCst);
        }
        if !self.noted.load(Relaxed) {
            self.noted.store(true, Release);
        }
        if self.low.load(SeqCst) && self.low.swap(false, SeqCst) {
            // Never keep an unused texture alive just to restore priority.
            let mut queue = RAISE.lock().unwrap_or_else(|e| e.into_inner());
            queue.push_back(Arc::downgrade(self));
            RAISE_PENDING.store(true, Release);
        }
    }

    /// Marks the copy queued for a lower priority if it has been used at
    /// least [`IDLE_MS`] ago and is not already lowered.
    fn mark_idle(&self, now: u64) -> bool {
        if !self.idle_ok || !self.noted.load(Acquire) || self.low.load(Relaxed) {
            return false;
        }
        let last = self.drawn.load(SeqCst);
        if now.saturating_sub(last) < IDLE_MS {
            return false;
        }
        // Close the race with note_drawn: either its stamp is visible on
        // recheck or it observes low and schedules a raise for the next tick.
        self.low.store(true, SeqCst);
        if self.drawn.load(SeqCst) != last {
            self.low.store(false, SeqCst);
            return false;
        }
        true
    }
}

/// Sets `priority` on every copy of `batch` in one `SetResidencyPriority`
/// call. `false` where no host is initialized yet, where the device lacks
/// `ID3D12Device1`, or where the driver refuses the call; the caller then
/// leaves the copies' states as they were before.
fn set_priority(batch: &[Arc<HostTexture>], priority: D3D12_RESIDENCY_PRIORITY) -> bool {
    // Not `host()`: a restore must not create the host from the frame path,
    // and the frame tick only runs long after the host is made.
    let Some(host) = crate::host::host_if_initialized() else {
        return false;
    };
    let Ok(device) = host.device.cast::<ID3D12Device1>() else {
        return false;
    };
    let objects: Result<Vec<_>, _> = batch
        .iter()
        .map(|copy| {
            debug_assert!(copy.idle_ok);
            copy.texture.cast::<ID3D12Pageable>().map(Some)
        })
        .collect();
    let Ok(objects) = objects else { return false };
    let priorities = vec![priority; objects.len()];
    let start = Instant::now();
    // SAFETY: every copy in `batch` is an individually committed resource
    // (`idle_ok`), and `batch` holds each alive through the call, so each
    // object is a live pageable; both arrays have `objects.len()` non-null
    // entries.
    let result = unsafe {
        device.SetResidencyPriority(objects.len() as u32, objects.as_ptr(), priorities.as_ptr())
    };
    MAX_US.fetch_max(start.elapsed().as_micros() as u64, Relaxed);
    if let Err(error) = result {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| tracing::warn!(%error, "idle texture priority update failed"));
        return false;
    }
    true
}

/// Restores up to [`BATCH`] queued copies to the default priority. Copies
/// that were dropped meanwhile are skipped; on failure the batch stays
/// queued for the next tick.
fn raise_pending() {
    let pending: Vec<_> = {
        let mut queue = RAISE.lock().unwrap_or_else(|e| e.into_inner());
        let count = queue.len().min(BATCH);
        let pending = queue.drain(..count).collect();
        RAISE_PENDING.store(!queue.is_empty(), Release);
        pending
    };
    let raised: Vec<_> = pending.iter().filter_map(Weak::upgrade).collect();
    if raised.is_empty() {
        return;
    }
    if set_priority(&raised, D3D12_RESIDENCY_PRIORITY_NORMAL) {
        RAISED.fetch_add(raised.len() as u64, Relaxed);
    } else {
        let mut queue = RAISE.lock().unwrap_or_else(|e| e.into_inner());
        queue.extend(pending);
        RAISE_PENDING.store(true, Release);
    }
}

/// Marks and returns up to [`BATCH`] idle copies as lowered. Every object
/// leaves the texture table before its host copy is cloned into the batch:
/// only `Arc` clones are taken under the lock, and `SetResidencyPriority`
/// runs outside it.
fn idle_batch(now: u64) -> Vec<Arc<HostTexture>> {
    let all = super::textures();
    all.iter()
        .filter_map(|&at| {
            let (copy, _) = super::resource(at as crate::object::This).host.made.get()?.as_ref()?;
            copy.mark_idle(now).then(|| copy.clone())
        })
        .take(BATCH)
        .collect()
}

fn lower_idle(now: u64) {
    let batch = idle_batch(now);
    if batch.is_empty() {
        return;
    }
    if set_priority(&batch, D3D12_RESIDENCY_PRIORITY_LOW) {
        LOWERED.fetch_add(batch.len() as u64, Relaxed);
    } else {
        for copy in batch {
            copy.low.store(false, SeqCst);
        }
    }
}

/// Called by the frame once per frame when opted in: restores copies used
/// since the last tick first, else lowers idle ones at most every
/// [`SWEEP_MS`]. Overlapping frame starts are skipped; no mutex is held
/// across a driver call.
pub(crate) fn residency_tick() {
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = now_ms();
    if !RAISE_PENDING.load(Acquire) && now.saturating_sub(LAST.load(Relaxed)) < SWEEP_MS {
        return;
    }
    if ACTIVE.swap(true, Acquire) {
        return;
    }
    if RAISE_PENDING.load(Acquire) {
        raise_pending();
    } else if now.saturating_sub(LAST.load(Relaxed)) >= SWEEP_MS {
        LAST.store(now, Relaxed);
        lower_idle(now);
    }
    ACTIVE.store(false, Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_committed_read_only_title_copies_are_eligible() {
        assert!(eligible(true, 0, None));
        assert!(eligible(true, 0x8, None));
        assert!(!eligible(false, 0, None));
        for flags in 1..=7 {
            assert!(!eligible(true, flags, None));
        }
        assert!(!eligible(true, 0, Some(0)));
    }

    fn idle_fixture() -> Arc<HostTexture> {
        let mut copy = super::super::copyback_tests::host_texture();
        Arc::get_mut(&mut copy).expect("fresh fixture").idle_ok = true;
        copy
    }

    #[test]
    fn default_off_skips_stamps() {
        if std::env::var_os("LARP_RESIDENCY_IDLE_LOW").is_some() {
            return;
        }
        assert!(!idle_low());
        let copy = idle_fixture();
        copy.note_drawn();
        assert!(!copy.noted.load(Relaxed));
        assert_eq!(copy.drawn.load(Relaxed), 0);
        assert_eq!(priority_counts(), [0; 3]);
    }

    #[test]
    fn only_noted_idle_copies_lower_and_next_use_raises_once() {
        crate::host::alone_in_process::alone(
            module_path!(),
            "only_noted_idle_copies_lower_and_next_use_raises_once",
            &[("LARP_RESIDENCY_IDLE_LOW", "1"), ("LARP_RESIDENCY_PRIORITY", "1")],
            || {
                assert!(idle_low());
                let copy = idle_fixture();
                let title = super::super::copyback_tests::listed_title_texture_hosted_by(copy.clone());
                let synthetic = super::super::copyback_tests::host_texture();
                assert!(!synthetic.idle_ok);
                let synthetic_title =
                    super::super::copyback_tests::listed_title_texture_hosted_by(synthetic.clone());

                // Never used since it was made, or not eligible: not lowered.
                assert!(idle_batch(0).is_empty());
                synthetic.note_drawn();
                assert!(!synthetic.noted.load(Relaxed));

                copy.note_drawn();
                let last = copy.drawn.load(Relaxed);
                assert!(copy.noted.load(Relaxed));
                assert!(idle_batch(last + IDLE_MS - 1).is_empty());
                assert!(!copy.low.load(Relaxed));
                let batch = idle_batch(last + IDLE_MS);
                assert_eq!(batch.len(), 1);
                assert!(Arc::ptr_eq(&batch[0], &copy));
                assert!(copy.low.load(Relaxed));
                // Already low: not marked or picked again.
                assert!(idle_batch(last + IDLE_MS).is_empty());

                copy.note_drawn();
                copy.note_drawn();
                assert!(RAISE_PENDING.load(Acquire));
                assert!(!copy.low.load(Relaxed));
                assert_eq!(RAISE.lock().unwrap_or_else(|e| e.into_inner()).len(), 1);
                // No host is initialized in this process, so the restore
                // cannot be applied and stays queued for the next tick.
                residency_tick();
                assert!(RAISE_PENDING.load(Acquire));
                assert_eq!(RAISED.load(Relaxed), 0);

                RAISE.lock().unwrap_or_else(|e| e.into_inner()).clear();
                RAISE_PENDING.store(false, Release);
                drop((title, synthetic_title, synthetic));
            },
        );
    }
}
