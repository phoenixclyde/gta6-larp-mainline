//! D3D12Core's event-ring cursor that lost bit 35 (`0x8_0000_0000`),
//! repaired where the committed ring twin proves the value.
//!
//! D3D12Core's `append dword event` helper (`D3D12Core+0xe6a24`) writes an
//! event into a 64 KiB ring; `ID3D12GraphicsCommandList::Reset`
//! (`D3D12Core+0x31fde0`) calls it at `+0x31fffc`. The ring object's cursor
//! at `[r11+0xb0]` should be the ring base copy (`[r11+0xa8]`) plus `0x1000`;
//! one crash had the cursor with bit 35 cleared (`0x1da3ebc1000` stored as
//! `0x1d23ebc1000`), so `mov [rax+rcx*4], r9d` at `D3D12Core+0xe6a79` wrote
//! into unmapped address space while the committed ring was intact one bit
//! away.
//!
//! D3D12Core loads after the process starts (larp creates its D3D12 device
//! later), so there is no startup point at which to place a guard in its
//! image. Instead [`install`] registers the vectored exception handler at
//! startup, and the handler locates the image lazily on a fault: the module
//! base is taken as `Rip - 0xe6a79` only when the 25 instruction bytes at
//! `Rip` are exactly the ones that faulted, and every gate below holds:
//!
//! - the exception is an access violation with `Info[0] == 1` (a write);
//! - `Rip` is the faulting instruction and `Info[1] == Rax == [R11+0xb0]`;
//! - `R11` is 8-aligned and readable, `Rcx == [R11+0xa0] < 0x3c00`,
//!   `[R11+0x18] == 0x10000`, `[R11+0x28] == Rbx`;
//! - `[Rsp+0x78] == base + 0x320001`, the return address in `Reset`;
//! - the twin `Rax ^ 0x8_0000_0000` is readable, the target of the
//!   re-executed store (`twin + Rcx*4`) is writable, and the ring base
//!   copy `[R11+0xa8]` is `twin - 0x1000`.
//!
//! The repair writes the twin to `[R11+0xb0]` and to `Rax` and leaves `Rip`
//! alone, so `mov [rax+rcx*4], r9d` re-executes against the committed ring;
//! one structured line (`d3d12 bit35:`) is logged. Every other fault goes on
//! to the crash report as it would. At most [`REPAIR_CAP`] repairs per
//! process, then the fault goes on as before. `LARP_D3D12_BIT35_GUARD=0`
//! leaves D3D12Core's code and faults untouched.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION;
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::table_clear_guard::{read_qword, read_u32, readable_range, writable_range};
use crate::title_bit35_guard::BIT35;

const SWITCH: &str = "LARP_D3D12_BIT35_GUARD";
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// Most repairs one process makes before the fault goes on.
pub const REPAIR_CAP: u32 = 32;

/// Offset of the faulting `mov [rax+rcx*4], r9d` in D3D12Core.
const SITE: usize = 0xe6a79;
/// The faulting instruction and the following 21 bytes of its function.
const SITE_BYTES: [u8; 25] = [
    0x44, 0x89, 0x0c, 0x88, 0x4c, 0x89, 0x5c, 0x24, 0x38, 0x48, 0x89, 0x7c, 0x24, 0x40, 0x45, 0x85, 0xc9, 0x74, 0x10, 0x41,
    0x83, 0xf9, 0x01, 0x75, 0x34,
];
/// Return address in `ID3D12GraphicsCommandList::Reset` at `[rsp+0x78]`.
const CALLER_RETURN: usize = 0x320001;
/// Ring size stored at `[r11+0x18]`.
const RING_SIZE: u64 = 0x10000;
/// Entry capacity of the ring: `(RING_SIZE - 0x1000) / 4`.
const RING_CAPACITY: u64 = 0x3c00;
/// Bytes of the ring object the handler reads (`r11+0x00..r11+0xb8`).
const RING_SPAN: usize = 0xb8;
/// Bytes of the twin the re-executed store writes and reads.
const TWIN_SPAN: usize = 4;

/// A candidate repair: the bit-35 twin and whether bit 35 was cleared in the
/// bad value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Repair {
    twin: u64,
    bit35_was_clear: bool,
}

/// Chooses the bit-35 twin of `bad` when the twin is committed and readable.
/// `readable` takes the address and the span the caller needs.
fn repair_candidate_with(bad: u64, twin_span: usize, readable: impl FnOnce(u64, usize) -> bool) -> Option<Repair> {
    if bad < MIN_VALID_ADDRESS {
        return None;
    }
    let twin = bad ^ BIT35;
    if twin < MIN_VALID_ADDRESS || !readable(twin, twin_span) {
        return None;
    }
    Some(Repair { twin, bit35_was_clear: bad & BIT35 == 0 })
}

fn repair_candidate(bad: u64, twin_span: usize) -> Option<Repair> {
    repair_candidate_with(bad, twin_span, |at, len| readable_range(at, len))
}

/// The loaded image base of D3D12Core for `rip`, when `rip` is exactly
/// `base + SITE` and the bytes there are the expected instruction. Read-only.
fn module_base(rip: usize) -> Option<usize> {
    let base = rip.checked_sub(SITE)?;
    let at = base.checked_add(SITE)?;
    if at != rip || !readable_range(rip as u64, SITE_BYTES.len()) {
        return None;
    }
    // SAFETY: `readable_range` confirmed the 25 bytes at `rip` are committed
    // and readable.
    let bytes = unsafe { std::slice::from_raw_parts(rip as *const u8, SITE_BYTES.len()) };
    if bytes != SITE_BYTES {
        return None;
    }
    Some(base)
}

/// The exact frame shape of the ring-append fault (`D3D12Core+0xe6a79`):
/// returns `(r11, bad)` when every register, stack slot and ring field
/// matches the crash. Read-only.
fn ring_shape(context: &CONTEXT, base: usize) -> Option<(u64, u64)> {
    let r11 = context.R11;
    let bad = context.Rax;
    if r11 & 0x7 != 0 || r11 < MIN_VALID_ADDRESS || bad < MIN_VALID_ADDRESS {
        return None;
    }
    if !readable_range(r11, RING_SPAN) {
        return None;
    }
    if read_qword(r11.checked_add(0x18)?)? != RING_SIZE {
        return None;
    }
    if read_qword(r11.checked_add(0x28)?)? != context.Rbx {
        return None;
    }
    let index = read_u32(r11.checked_add(0xa0)?)? as u64;
    if index >= RING_CAPACITY || context.Rcx != index {
        return None;
    }
    if read_qword(r11.checked_add(0xb0)?)? != bad {
        return None;
    }
    let rsp = context.Rsp;
    let base = base as u64;
    if read_qword(rsp.checked_add(0x78)?)? != base.checked_add(CALLER_RETURN as u64)? {
        return None;
    }
    Some((r11, bad))
}

/// The repaired ring-append details, after the shape and candidate checks.
struct RingFix {
    r11: u64,
    bad: u64,
    repair: Repair,
}

impl RingFix {
    /// Puts the twin back into the ring object's cursor and into `rax`; the
    /// caller then resumes the same instruction with `Rip` unchanged.
    fn apply(&self, context: &mut CONTEXT) {
        // SAFETY: `ring_fix_with` confirmed `r11+0xb0` is writable.
        unsafe {
            (self.r11.wrapping_add(0xb0) as *mut u64).write_unaligned(self.repair.twin);
        }
        context.Rax = self.repair.twin;
    }
}

fn ring_fix_with(
    context: &CONTEXT,
    base: usize,
    faulted: u64,
    candidate: impl FnOnce(u64, usize) -> Option<Repair>,
) -> Option<RingFix> {
    let (r11, bad) = ring_shape(context, base)?;
    if faulted != bad {
        return None;
    }
    let repair = candidate(bad, TWIN_SPAN)?;
    let ring_base = repair.twin.checked_sub(0x1000)?;
    if read_qword(r11.checked_add(0xa8)?)? != ring_base {
        return None;
    }
    if !writable_range(r11.checked_add(0xb0)?, 8) {
        return None;
    }
    let target = repair.twin.checked_add(context.Rcx.checked_mul(4)?)?;
    if !writable_range(target, TWIN_SPAN) {
        return None;
    }
    Some(RingFix { r11, bad, repair })
}

fn ring_fix(context: &CONTEXT, base: usize, faulted: u64) -> Option<RingFix> {
    ring_fix_with(context, base, faulted, repair_candidate)
}

/// Repairs made since process start, capped at [`REPAIR_CAP`].
static REPAIRED: AtomicU32 = AtomicU32::new(0);
/// Whether the cap-reached line has been logged.
static CAP_SAID: AtomicBool = AtomicBool::new(false);
/// Whether the handler is registered.
static INSTALLED: AtomicBool = AtomicBool::new(false);
/// Serializes install: registration happens once, and the exception path
/// stays lock-free.
static INSTALL_LOCK: Mutex<()> = Mutex::new(());

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its site.
    unsafe { handle(info) }
}

/// Puts the twin in the ring cursor and `rax` and resumes the same
/// instruction. Returns `CONTINUE_SEARCH` when anything does not match.
///
/// # Safety
/// `info` is an exception being dispatched, as a handler is given it.
unsafe fn handle(info: *mut EXCEPTION_POINTERS) -> i32 {
    if info.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: the system passes a valid EXCEPTION_POINTERS structure.
    let pointers = unsafe { &*info };
    if pointers.ExceptionRecord.is_null() || pointers.ContextRecord.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: both pointers were checked non-null above and come from the system.
    let record = unsafe { &*pointers.ExceptionRecord };
    // SAFETY: as above; the context is this faulting thread's.
    let context = unsafe { &mut *pointers.ContextRecord };
    if record.ExceptionCode != EXCEPTION_ACCESS_VIOLATION || record.NumberParameters < 2 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // Only writes take this path; reads go on to the crash report.
    if record.ExceptionInformation[0] != 1 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let rip = context.Rip as usize;
    let Some(base) = module_base(rip) else {
        return EXCEPTION_CONTINUE_SEARCH;
    };
    let faulted = record.ExceptionInformation[1] as u64;
    let Some(fix) = ring_fix(context, base, faulted) else {
        return EXCEPTION_CONTINUE_SEARCH;
    };
    loop {
        let done = REPAIRED.load(Ordering::Relaxed);
        if done >= REPAIR_CAP {
            if !CAP_SAID.swap(true, Ordering::Relaxed) {
                larp_core::deferred_log::log(format_args!(
                    "d3d12 bit35: repair cap of {REPAIR_CAP} reached at D3D12Core+{:#x}, fault goes on",
                    rip.wrapping_sub(base)
                ));
            }
            return EXCEPTION_CONTINUE_SEARCH;
        }
        if REPAIRED
            .compare_exchange_weak(done, done.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
        {
            fix.apply(context);
            let n = done.saturating_add(1);
            if n <= 8 || n.is_power_of_two() {
                larp_core::deferred_log::log(format_args!(
                    "d3d12 bit35: repaired event-ring cursor at D3D12Core+{:#x} ({n}/{REPAIR_CAP}): tid={} bad={:#x} twin={:#x} bit35_was_{} ring={:#x} owner={:#x}",
                    rip.wrapping_sub(base),
                    unsafe { GetCurrentThreadId() },
                    fix.bad,
                    fix.repair.twin,
                    if fix.repair.bit35_was_clear { "clear" } else { "set" },
                    fix.r11,
                    context.Rbx
                ));
            }
            return EXCEPTION_CONTINUE_EXECUTION;
        }
    }
}

/// Registers the D3D12Core bit-35 repair handler, unless
/// `LARP_D3D12_BIT35_GUARD=0`. D3D12Core may not be loaded yet: the handler
/// locates and validates its code on the first fault.
pub fn install() {
    const WITHOUT: &str = "an event-ring cursor that lost bit 35 keeps ending the run at D3D12Core+0xe6a79";
    if larp_core::switch::asked(SWITCH) == Some(false) {
        tracing::info!("d3d12 bit35: D3D12Core's code stays as it is ({SWITCH}=0); {WITHOUT}");
        return;
    }
    let _lock = INSTALL_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if INSTALLED.load(Ordering::Acquire) {
        tracing::debug!("d3d12 bit35: guard already in place");
        return;
    }
    // SAFETY: the handler reads only validated memory and changes the
    // context only for its one site.
    if unsafe { AddVectoredExceptionHandler(1, Some(on_fault)) }.is_null() {
        tracing::warn!("d3d12 bit35: the system did not register the exception handler; {WITHOUT}");
        return;
    }
    INSTALLED.store(true, Ordering::Release);
    tracing::info!("hook: D3D12Core bit-35 event-ring cursor repair placed (D3D12Core+{SITE:#x}, checked at the first fault)");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The crash's corrupt cursor `0x1d23ebc1000` and its bit-35 twin
    /// `0x1da3ebc1000` (ring base `0x1da3ebc0000` plus `0x1000`).
    const CRASH_BAD: u64 = 0x1_D23EB_C1000;
    const CRASH_TWIN: u64 = 0x1_DA3EB_C1000;
    const CRASH_OWNER: u64 = 0x808F_79B420;

    /// A 16-byte aligned byte buffer for frames that need alignment.
    #[repr(align(16))]
    struct Aligned<const N: usize>([u8; N]);

    fn put_q(buf: &mut [u8], at: usize, value: u64) {
        buf[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn put_d(buf: &mut [u8], at: usize, value: u32) {
        buf[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn candidate_needs_a_readable_twin() {
        let readable = |addr: u64, _len: usize| addr == CRASH_TWIN;
        assert_eq!(
            repair_candidate_with(CRASH_BAD, TWIN_SPAN, readable),
            Some(Repair { twin: CRASH_TWIN, bit35_was_clear: true })
        );
        assert_eq!(repair_candidate_with(CRASH_BAD, TWIN_SPAN, |_, _| false), None);
        assert_eq!(repair_candidate_with(0xffff, TWIN_SPAN, readable), None);
        // Bit 35 set in the bad value: the twin clears it.
        assert_eq!(
            repair_candidate_with(CRASH_TWIN, TWIN_SPAN, |a, _| a == CRASH_BAD),
            Some(Repair { twin: CRASH_BAD, bit35_was_clear: false })
        );
    }

    #[test]
    fn a_heap_pointer_is_not_a_candidate_without_its_bit35_twin() {
        let buf = vec![0u8; 0x100];
        let at = buf.as_ptr() as u64;
        assert!(readable_range(at, TWIN_SPAN));
        assert_eq!(repair_candidate(at, TWIN_SPAN), None);
    }

    #[test]
    fn module_base_is_found_only_at_the_expected_site_bytes() {
        let mut image = vec![0u8; SITE + SITE_BYTES.len()];
        image[SITE..SITE + SITE_BYTES.len()].copy_from_slice(&SITE_BYTES);
        let base = image.as_ptr() as usize;
        assert_eq!(module_base(base + SITE), Some(base));
        // A changed byte at the site rejects.
        image[SITE + 7] ^= 0x01;
        assert_eq!(module_base(base + SITE), None);
        image[SITE + 7] ^= 0x01;
        // An address too low to hold the site rejects.
        assert_eq!(module_base(SITE - 1), None);
        // The expected bytes at another offset are not the module's site.
        assert_eq!(module_base(base + SITE + 1), None);
    }

    fn ring_context(stack: &mut [u8], ring: &mut [u8], base: usize) -> CONTEXT {
        let rsp = stack.as_mut_ptr() as u64;
        let r11 = ring.as_mut_ptr() as u64;
        put_q(stack, 0x78, (base + CALLER_RETURN) as u64);
        put_q(ring, 0x18, RING_SIZE);
        put_q(ring, 0x28, CRASH_OWNER);
        put_d(ring, 0xa0, 0);
        put_q(ring, 0xa8, CRASH_TWIN - 0x1000);
        put_q(ring, 0xb0, CRASH_BAD);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rax = CRASH_BAD;
        context.Rbx = CRASH_OWNER;
        context.Rcx = 0;
        context.R11 = r11;
        context.Rsp = rsp;
        context.Rip = (base + SITE) as u64;
        context
    }

    #[test]
    fn ring_shape_accepts_the_crash_frame_and_rejects_changes() {
        let base = 0x7FFA_CF7D_0000usize;
        let mut stack = Aligned([0u8; 0xC0]);
        let mut ring = Aligned([0u8; 0xC0]);
        let mut context = ring_context(&mut stack.0, &mut ring.0, base);
        let r11 = context.R11;
        assert_eq!(ring_shape(&context, base), Some((r11, CRASH_BAD)));

        // Wrong/unaligned r11.
        context.R11 = r11 + 1;
        assert_eq!(ring_shape(&context, base), None);
        context.R11 = 0;
        assert_eq!(ring_shape(&context, base), None);
        context.R11 = r11;

        // Wrong rax (must equal the stored cursor at [r11+0xb0]).
        context.Rax = CRASH_BAD + 4;
        assert_eq!(ring_shape(&context, base), None);
        context.Rax = CRASH_BAD;

        // Ring size at [r11+0x18] must be 0x10000.
        put_q(&mut ring.0, 0x18, 0xf000);
        assert_eq!(ring_shape(&context, base), None);
        put_q(&mut ring.0, 0x18, RING_SIZE);

        // Owner at [r11+0x28] must be rbx.
        put_q(&mut ring.0, 0x28, CRASH_OWNER ^ 0x10);
        assert_eq!(ring_shape(&context, base), None);
        put_q(&mut ring.0, 0x28, CRASH_OWNER);
        context.Rbx = CRASH_OWNER ^ 0x10;
        assert_eq!(ring_shape(&context, base), None);
        context.Rbx = CRASH_OWNER;

        // The count at [r11+0xa0] must be below the ring capacity and equal rcx.
        put_d(&mut ring.0, 0xa0, 0x3c00);
        context.Rcx = 0x3c00;
        assert_eq!(ring_shape(&context, base), None);
        put_d(&mut ring.0, 0xa0, 0);
        context.Rcx = 0x3c00;
        assert_eq!(ring_shape(&context, base), None);
        put_d(&mut ring.0, 0xa0, 7);
        context.Rcx = 0;
        assert_eq!(ring_shape(&context, base), None);
        put_d(&mut ring.0, 0xa0, 0);
        context.Rcx = 0;

        // The stored cursor at [r11+0xb0] must equal rax.
        put_q(&mut ring.0, 0xb0, CRASH_BAD + 0x1000);
        assert_eq!(ring_shape(&context, base), None);
        put_q(&mut ring.0, 0xb0, CRASH_BAD);

        // Caller return address at [rsp+0x78] must be D3D12Core base+0x320001.
        put_q(&mut stack.0, 0x78, (base + CALLER_RETURN + 1) as u64);
        assert_eq!(ring_shape(&context, base), None);
        put_q(&mut stack.0, 0x78, 0);
        assert_eq!(ring_shape(&context, base), None);
        put_q(&mut stack.0, 0x78, (base + CALLER_RETURN) as u64);
        assert_eq!(ring_shape(&context, base), Some((r11, CRASH_BAD)));
        // Another base makes the return address mismatch.
        assert_eq!(ring_shape(&context, base + 0x1000), None);

        // A heap bad pointer is not reserved-private and has no readable twin
        // through the real candidate check.
        assert!(ring_fix(&context, base, CRASH_BAD).is_none());
    }

    #[test]
    fn ring_fix_needs_the_twin_base_and_applies_to_cursor_and_rax() {
        let base = 0x7FFA_CF7D_0000usize;
        let mut stack = Aligned([0u8; 0xC0]);
        let mut ring = Aligned([0u8; 0xC0]);
        let twin_buf = Aligned([0u8; 0x40]);
        let mut context = ring_context(&mut stack.0, &mut ring.0, base);
        let r11 = context.R11;
        let twin = twin_buf.0.as_ptr() as u64;
        put_q(&mut ring.0, 0xa8, twin - 0x1000);
        let candidate = |bad: u64, span: usize| {
            assert_eq!(bad, CRASH_BAD);
            assert_eq!(span, TWIN_SPAN);
            Some(Repair { twin, bit35_was_clear: true })
        };
        let fix = ring_fix_with(&context, base, CRASH_BAD, candidate).expect("ring base copy holds twin-0x1000");

        // The fault address must be rax itself.
        assert!(ring_fix_with(&context, base, CRASH_BAD + 4, candidate).is_none());
        // No candidate (twin not readable) rejects.
        assert!(ring_fix_with(&context, base, CRASH_BAD, |_, _| None).is_none());
        // The ring base copy at [r11+0xa8] must be twin - 0x1000.
        put_q(&mut ring.0, 0xa8, twin - 0x2000);
        assert!(ring_fix_with(&context, base, CRASH_BAD, candidate).is_none());
        // A twin whose re-executed store target is not writable rejects.
        put_q(&mut ring.0, 0xa8, base as u64);
        let unwritable = |_: u64, _: usize| Some(Repair { twin: base as u64 + 0x1000, bit35_was_clear: true });
        assert!(ring_fix_with(&context, base, CRASH_BAD, unwritable).is_none());
        put_q(&mut ring.0, 0xa8, twin - 0x1000);

        // Applying writes the twin back into [r11+0xb0] and rax; rips stays.
        let rip = context.Rip;
        fix.apply(&mut context);
        assert_eq!(context.Rax, twin);
        assert_eq!(context.Rip, rip, "Rip must stay at the faulting instruction");
        assert_eq!(read_qword(r11 + 0xb0), Some(twin));
        assert_eq!(context.Rbx, CRASH_OWNER);
        assert_eq!(context.R11, r11);
        assert_eq!(read_qword(r11 + 0x28), Some(CRASH_OWNER));
        assert_eq!(read_qword(r11 + 0xa8), Some(twin - 0x1000));
    }
}
