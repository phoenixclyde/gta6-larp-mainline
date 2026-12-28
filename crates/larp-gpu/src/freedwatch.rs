//! Freed-range write probe (T-583).
//!
//! The three MI_SECURE crashes (B24-1, B26-1, B26-2) all reported a corrupted
//! mimalloc free list at an allocation point that was only a victim. A
//! candidate writer is a deferred CPU write into a title buffer the title has
//! already released (a read-back landing, or a `Step::Copy` made after the
//! buffer went back to the allocator). With `LARP_FREED_WRITE_PROBE=1` this
//! keeps a lock-free ring of the last few thousand title-memory frees
//! (`Memory::drop`, `XMemFreeDefault`) and warns the first times a write into
//! title memory (`read_backs`, `host::write_mapped`, `copy_mapped` with a
//! title destination) overlaps one of them. Diagnostic only: it never changes
//! what is written. Read once; runtime-only (no shader or pipeline input).

use std::sync::atomic::{AtomicU64, AtomicU8, Ordering::Acquire, Ordering::Relaxed, Ordering::Release};

/// `LARP_FREED_WRITE_PROBE`: on/off switch, read once.
const ENV: &str = "LARP_FREED_WRITE_PROBE";
/// How many recent frees are remembered.
const SLOTS: usize = 4096;
/// Most overlapping writes logged with details in one run.
const LOG_CAP: u64 = 16;

struct Slot {
    at: AtomicU64,
    size: AtomicU64,
    seq: AtomicU64,
}

#[allow(clippy::declare_interior_mutable_const)]
const EMPTY: Slot = Slot {
    at: AtomicU64::new(0),
    size: AtomicU64::new(0),
    seq: AtomicU64::new(0),
};

static RING: [Slot; SLOTS] = [EMPTY; SLOTS];
static NEXT: AtomicU64 = AtomicU64::new(0);
static MODE: AtomicU8 = AtomicU8::new(u8::MAX);
static HITS: AtomicU64 = AtomicU64::new(0);

fn on() -> bool {
    let cached = MODE.load(Relaxed);
    if cached != u8::MAX {
        return cached == 1;
    }
    let value = larp_core::switch::on(ENV);
    MODE.store(u8::from(value), Relaxed);
    value
}

/// Notes that `[at, at + size)` was just given back to its allocator. Does
/// nothing unless the probe is on.
pub fn note_freed(at: usize, size: usize) {
    if !on() {
        return;
    }
    record(at, size);
}

fn record(at: usize, size: usize) {
    if at == 0 || size == 0 {
        return;
    }
    let n = NEXT.fetch_add(1, Relaxed);
    let slot = &RING[(n as usize) % SLOTS];
    slot.at.store(at as u64, Relaxed);
    slot.size.store(size as u64, Relaxed);
    slot.seq.store(n + 1, Release);
}

/// Checks `[at, at + len)` against the remembered frees. Returns the newest
/// hit as `(freed_at, freed_size, position)` where `position` is 0 for the
/// latest free, or `None`.
fn look(at: usize, len: usize) -> Option<(u64, u64, u64)> {
    if at == 0 || len == 0 {
        return None;
    }
    let (start, end) = (at as u64, at as u64 + len as u64);
    let n = NEXT.load(Acquire);
    let upto = n.min(SLOTS as u64);
    for back in 0..upto {
        let seq = n - back;
        let slot = &RING[((seq - 1) as usize) % SLOTS];
        if slot.seq.load(Acquire) != seq {
            continue;
        }
        let freed_at = slot.at.load(Relaxed);
        let freed_size = slot.size.load(Relaxed);
        let freed_end = freed_at.saturating_add(freed_size);
        if freed_at < end && start < freed_end {
            return Some((freed_at, freed_size, back));
        }
    }
    None
}

/// Checks a write of `len` bytes at `at` into title memory against recently
/// freed title blocks; on the first [`LOG_CAP`] hits logs the site and the
/// freed range. Always false when the probe is off.
pub fn check(site: &str, at: usize, len: usize) -> bool {
    if !on() {
        return false;
    }
    let Some((freed_at, freed_size, back)) = look(at, len) else {
        return false;
    };
    let hit = HITS.fetch_add(1, Relaxed) + 1;
    if hit <= LOG_CAP {
        tracing::warn!(
            site,
            at = ?format!("{at:#x}"),
            len,
            freed_at = ?format!("{freed_at:#x}"),
            freed_size,
            frees_ago = back,
            hit,
            "freed-write probe: a write into title memory overlaps a recently freed title block \
             (it may since have been reallocated)"
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn a_write_into_a_freed_range_is_found_and_neighbours_are_not() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let base = 0x1_2000_0000usize;
        record(base, 64);
        let hit = look(base + 16, 16).expect("inside the freed range");
        assert_eq!((hit.0, hit.1), (base as u64, 64));
        assert!(look(base + 64, 16).is_none(), "just past the end");
        assert!(look(base + 48, 32).is_some(), "starting inside, ending after");
        assert!(look(base - 16, 32).is_some(), "starting before, ending inside");
        assert!(look(base - 16, 16).is_none(), "just before the start");
        assert!(look(0x1_3000_0000, 64).is_none(), "elsewhere");
    }

    #[test]
    fn the_ring_forgets_the_oldest_frees() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let base = 0x1_4000_0000usize;
        for i in 0..=SLOTS {
            record(base + i * 0x1000, 32);
        }
        assert!(look(base, 32).is_none(), "the first free fell out of the ring");
        assert!(look(base + SLOTS * 0x1000, 32).is_some(), "the newest one is kept");
    }
}
