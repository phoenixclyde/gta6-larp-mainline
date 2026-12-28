//! Bit-35 pointer diagnostic (T-582).
//!
//! `1 << 35` (`0x8_0000_0000`) is a flag bit in many of the title's qword
//! fields (101 `movabs` sites in its `.text`, beside `bt`/`or`/`btr`/`and`
//! on bit 35). Pointers that differ from a plausible one only in bit 35 have
//! crashed several runs. With `LARP_PTR35_PROBE=1` this checks pointers at a
//! few entry points before they are used, logs the first [`LOG_CAP`] suspects
//! with a backtrace, and with `2` continues on the corrected pointer where the
//! place allows it. Read once; runtime-only (no shader or pipeline input).

use std::ops::Range;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

/// Bit 35: the title's flag bit, and the bit seen flipped in pointers.
pub const BIT35: u64 = 0x8_0000_0000;
/// The band the B24-2 crash's heap pointers (and the other pointers of that
/// frame) lay in: bit 39 set, bit 35 clear. Other allocations (mimalloc's
/// own, some HLE vectors) sit in bands where bit 35 is an address bit and are
/// left [`Verdict::Clean`].
pub const HOST_HEAP: Range<u64> = 0x80_0000_0000..0x88_0000_0000;

/// What a pointer-sized value looks like.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// Nothing known to be wrong: inside a known band as it stands, or in no
    /// band this knows.
    Clean,
    /// Bit 35 set on a host-heap-band value: `fixed` is `value - BIT35`, in
    /// [`HOST_HEAP`].
    HeapBit35Set { fixed: u64 },
    /// Outside the image range `[base, base + len)` but inside it with bit 35
    /// flipped: `fixed` is that in-range value; `set` says which way (`true`:
    /// the value has bit 35 set and the fix clears it).
    TitleBit35Flipped { fixed: u64, set: bool },
}

/// Classifies `value`; `title` is a known image's `[base, base + len)` (the
/// title's, or another DLL's) when the caller knows it.
pub fn pointer_sane(value: u64, title: Option<(u64, u64)>) -> Verdict {
    if let Some((base, len)) = title {
        let inside = |v: u64| v >= base && v - base < len;
        if inside(value) {
            return Verdict::Clean;
        }
        if inside(value ^ BIT35) {
            return Verdict::TitleBit35Flipped {
                fixed: value ^ BIT35,
                set: value & BIT35 != 0,
            };
        }
    }
    if value & BIT35 != 0 && HOST_HEAP.contains(&(value ^ BIT35)) {
        return Verdict::HeapBit35Set {
            fixed: value ^ BIT35,
        };
    }
    Verdict::Clean
}

/// Most suspects logged with a backtrace in one run.
const LOG_CAP: u64 = 8;

static MODE: AtomicU32 = AtomicU32::new(u32::MAX);
static HITS: AtomicU64 = AtomicU64::new(0);

/// `LARP_PTR35_PROBE`: `0` off, `1` log the first suspects, `2` also continue
/// on the corrected pointer where the caller offers it. Read once.
pub fn mode() -> u32 {
    let cached = MODE.load(Relaxed);
    if cached != u32::MAX {
        return cached;
    }
    let parsed = match larp_core::switch::number::<u32>("LARP_PTR35_PROBE") {
        Some(m @ 0..=2) => m,
        Some(other) => {
            tracing::warn!("ptr35 probe: LARP_PTR35_PROBE={other} is not 0, 1 or 2; off");
            0
        }
        None => 0,
    };
    MODE.store(parsed, Relaxed);
    parsed
}

/// Checks a pointer-sized value at `site` (the container `field` named): a
/// suspect is counted and, for the first [`LOG_CAP`], logged with a backtrace.
/// Returns the corrected value when mode `2` asks the caller to carry on with
/// it; `None` when the value is clean or the probe is off or only logging.
pub fn probe(site: &str, value: u64, field: &str, title: Option<(u64, u64)>) -> Option<u64> {
    let mode = mode();
    if mode == 0 {
        return None;
    }
    let (fixed, kind) = match pointer_sane(value, title) {
        Verdict::Clean => return None,
        Verdict::HeapBit35Set { fixed } => (fixed, "heap-band bit35 set"),
        Verdict::TitleBit35Flipped { fixed, set: true } => (fixed, "image-range bit35 set"),
        Verdict::TitleBit35Flipped { fixed, set: false } => (fixed, "image-range bit35 cleared"),
    };
    let n = HITS.fetch_add(1, Relaxed) + 1;
    if n <= LOG_CAP {
        let stack = std::backtrace::Backtrace::force_capture();
        tracing::warn!(
            "ptr35 probe: {site} {field} raw={value:#x} ({kind}) fixed={fixed:#x} hit={n}\n{stack}"
        );
    }
    (mode >= 2).then_some(fixed)
}

/// [`probe`] on a vector's buffer before it is written. In mode `2`: puts the
/// vector on the corrected pointer when it is a host-heap one (the old
/// pointer is forgotten, not freed) and returns `true`; else `false`.
pub fn probe_vec<T>(site: &str, vec: &mut Vec<T>, field: &str) -> bool {
    let raw = vec.as_ptr() as usize as u64;
    let Some(fixed) = probe(site, raw, field, None) else {
        return false;
    };
    let (len, cap) = (vec.len(), vec.capacity());
    if cap == 0 || !HOST_HEAP.contains(&fixed) {
        return false;
    }
    // SAFETY: the vector owned `cap` elements at the corrupted pointer; the
    // corrected pointer is taken to be that same allocation with bit 35
    // cleared (the diagnostic's premise).
    unsafe {
        let mut old = Vec::from_raw_parts(fixed as usize as *mut T, len, cap);
        std::mem::swap(vec, &mut old);
        std::mem::forget(old);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_band_bit35_set_is_caught_and_other_bands_pass() {
        assert_eq!(pointer_sane(0x80bfb01600, None), Verdict::Clean);
        assert_eq!(
            pointer_sane(0x88bfb01600, None),
            Verdict::HeapBit35Set {
                fixed: 0x80bfb01600
            }
        );
        assert_eq!(
            pointer_sane(0x89430dbd00, None),
            Verdict::HeapBit35Set {
                fixed: 0x81430dbd00
            }
        );
        // Bands where bit 35 is an address bit are not judged.
        assert_eq!(pointer_sane(0xd1a5eed40, None), Verdict::Clean);
        assert_eq!(pointer_sane(0xbb31228f00, None), Verdict::Clean);
    }

    #[test]
    fn image_range_catches_both_polarities() {
        // 0x7ffb1bdd8a10 -> 0x7ff31bdd8a10: bit 35 cleared, the fix sets it.
        let range = Some((0x7ffb_1bdd_0000, 0x10_0000));
        assert_eq!(pointer_sane(0x7ffb_1bdd_8a10, range), Verdict::Clean);
        assert_eq!(
            pointer_sane(0x7ff3_1bdd_8a10, range),
            Verdict::TitleBit35Flipped {
                fixed: 0x7ffb_1bdd_8a10,
                set: false
            }
        );
        // 0x7ff1ce027080 -> 0x7ff9ce027080: bit 35 set, the fix clears it.
        let range = Some((0x7ff1_ce00_0000, 0x10_0000));
        assert_eq!(pointer_sane(0x7ff1_ce02_7080, range), Verdict::Clean);
        assert_eq!(
            pointer_sane(0x7ff9_ce02_7080, range),
            Verdict::TitleBit35Flipped {
                fixed: 0x7ff1_ce02_7080,
                set: true
            }
        );
        // Outside both ranges: not this probe's to judge.
        assert_eq!(
            pointer_sane(0x7ffb_1bdd_8a10, Some((0x7ff9_0000_0000, 0x1_0000))),
            Verdict::Clean
        );
        // A heap-band value still falls through when an image range is given.
        assert_eq!(
            pointer_sane(0x88bfb01600, Some((0x7ffb_1bdd_0000, 0x1_0000))),
            Verdict::HeapBit35Set {
                fixed: 0x80bfb01600
            }
        );
    }
}
