//! Pointers of the title that flipped bit 35 (`0x8_0000_0000`) at two
//! observed crash sites, repaired where a committed twin proves the value.
//!
//! Two crashes after long runs faulted inside the title reading a reserved,
//! never-committed address (both on worker threads; B33 `title+0x500dbee`,
//! B34 `title+0x4dd4463`). In each minidump the bad pointer was a live heap
//! pointer with bit 35 cleared (`ptr - 0x8_0000_0000`): B33's `rdx`
//! `0x5_2ce56540` against the caller's own parent `0xd_2ce56540`, and B34's
//! `r15` `0x6_be6737d0` against the `0xe_be6737d0` that 75 neighbouring
//! entries of the same vertex-feed list use. This is the single-bit-35
//! pointer family already recorded (T-321, T-582), not a ring lifetime bug.
//!
//! **Bounds ctor (`title+0x500dbee`)**: `mov eax, [rdx+0x300]` builds a
//! bounds helper (`this=rcx`, `src=rdx`) from a child's geometry record;
//! the caller (`title+0x500db20`) had already stored the child's `+0x10`
//! pointer (corrupt) into `rdx`/`rbx` and `[this+8]`. It is called from the
//! loop over `[parent+0x108]` children (`title+0x500d980`, return
//! `title+0x500da02`; inner return `title+0x500db75`).
//!
//! **Vertex feed (`title+0x4dd4463`)**: `movzx ebp, word [r15+0x130]` while
//! iterating 0x10-byte descriptors (`rsi`, object pointer at `+0`, u16 index
//! at `+0xc`); `r15 = [rsi]` was the corrupt entry's object pointer.
//!
//! The handler recognizes only an access violation at those two instructions
//! with the exact register/stack shape of the crashing calls, the bad pointer
//! inside a private `MEM_RESERVE` region with no access, and the bit-35 twin
//! committed and readable across the offsets the title reads next. It then
//! puts the twin back into the owning slot and registers, logs one structured
//! line (`title bit35:`) and resumes the same instruction
//! (`EXCEPTION_CONTINUE_EXECUTION`, `Rip` unchanged). Every other fault goes
//! on to the crash report as it would.
//!
//! `LARP_TITLE_BIT35_GUARD=0` leaves the title's code and faults untouched.
//! At most [`REPAIR_CAP`] repairs per process, then the fault goes on as
//! today, so a widely damaged heap still ends the run.

use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION;
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    PVECTORED_EXCEPTION_HANDLER,
};
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_PRIVATE, MEM_RESERVE, VirtualQuery,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::table_clear_guard::{SiteMismatch, check_named_sites, read_qword, read_u32, readable_range, writable_range};

const SWITCH: &str = "LARP_TITLE_BIT35_GUARD";
/// The BLAKE3 of the only build the offsets below are for.
const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// The pointer bit that flips between a faulting value and its live twin.
pub const BIT35: u64 = 0x8_0000_0000;
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// Most repairs one process makes before the fault goes on.
pub const REPAIR_CAP: u32 = 32;

/// Bounds ctor (`title+0x500dbc0..0x500dc39`) prologue and faulting site.
const BOUNDS_PROLOGUE: usize = 0x500_dbc0;
const BOUNDS_PROLOGUE_BYTES: [u8; 16] = [
    0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0x51, 0x08, 0x48, 0xc7, 0x41, 0x10, 0x00,
];
const BOUNDS_SITE: usize = 0x500_dbee;
const BOUNDS_SITE_BYTES: [u8; 19] = [
    0x8b, 0x82, 0x00, 0x03, 0x00, 0x00, 0x89, 0x41, 0x20, 0x4c, 0x89, 0x09, 0x48, 0x8b, 0x82, 0xf8, 0x02, 0x00, 0x00,
];
/// Return address in the inner caller (`title+0x500db20`) at `[rsp+0x38]`.
const BOUNDS_RETURN_INNER: usize = 0x500_db75;
/// Return address in the outer caller (`title+0x500d980`) at `[rsp+0xc8]`.
const BOUNDS_RETURN_OUTER: usize = 0x500_da02;
/// The faulting read is `[rdx+0x300]`; the twin must be readable for it.
const BOUNDS_TWIN_SPAN: usize = 0x304;

/// Vertex/instance feed (`title+0x4dd4340..0x4dd4812`) prologue and site.
const FEED_PROLOGUE: usize = 0x4dd_4340;
const FEED_PROLOGUE_BYTES: [u8; 19] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x28, 0x01, 0x00, 0x00,
];
const FEED_SITE: usize = 0x4dd_4463;
const FEED_SITE_BYTES: [u8; 15] = [
    0x41, 0x0f, 0xb7, 0xaf, 0x30, 0x01, 0x00, 0x00, 0x49, 0x8b, 0x07, 0x4b, 0x8d, 0x0c, 0x64,
];
/// Return address of the two callers at `[rsp+0x168]`.
const FEED_RETURN_A: usize = 0x35d_190f;
const FEED_RETURN_B: usize = 0x35d_19bd;
/// The faulting read is `[r15+0x130]` (u16); the twin must cover it.
const FEED_TWIN_SPAN: usize = 0x132;

/// A candidate repair: the bit-35 twin and whether bit 35 was cleared in the
/// bad value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Repair {
    twin: u64,
    bit35_was_clear: bool,
}

/// Chooses the bit-35 twin of `bad` when `bad` lies in reserved private
/// memory and the twin is committed and readable. `reserved` and `readable`
/// take the address and the span the caller needs.
fn repair_candidate_with(
    bad: u64,
    twin_span: usize,
    reserved: impl FnOnce(u64, usize) -> bool,
    readable: impl FnOnce(u64, usize) -> bool,
) -> Option<Repair> {
    if bad < MIN_VALID_ADDRESS {
        return None;
    }
    if !reserved(bad, twin_span) {
        return None;
    }
    let twin = bad ^ BIT35;
    if twin < MIN_VALID_ADDRESS || !readable(twin, twin_span) {
        return None;
    }
    Some(Repair { twin, bit35_was_clear: bad & BIT35 == 0 })
}

fn repair_candidate(bad: u64, twin_span: usize) -> Option<Repair> {
    repair_candidate_with(bad, twin_span, reserved_private, |at, len| readable_range(at, len))
}

/// `VirtualQuery` of `at`, or `None` when the query fails.
fn query(at: u64) -> Option<MEMORY_BASIC_INFORMATION> {
    let mut mbi = MaybeUninit::<MEMORY_BASIC_INFORMATION>::uninit();
    // SAFETY: `mbi` is valid writable storage for the query, and
    // `VirtualQuery` only reads the page tables.
    let got = unsafe {
        VirtualQuery(
            at as *const c_void,
            mbi.as_mut_ptr(),
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if got != std::mem::size_of::<MEMORY_BASIC_INFORMATION>() {
        return None;
    }
    // SAFETY: `VirtualQuery` filled the whole structure, checked above.
    Some(unsafe { mbi.assume_init() })
}

/// Whether `[addr, addr + len)` lies wholly in private `MEM_RESERVE` regions
/// with no access (the 24 GiB arena a bit-35-cleared pointer lands in).
fn reserved_private(addr: u64, len: usize) -> bool {
    let Some(end) = addr.checked_add(len as u64) else {
        return false;
    };
    if addr < MIN_VALID_ADDRESS || end > usize::MAX as u64 {
        return false;
    }
    let mut at = addr;
    while at < end {
        let Some(mbi) = query(at) else {
            return false;
        };
        if mbi.State != MEM_RESERVE || mbi.Protect != 0 || mbi.Type != MEM_PRIVATE {
            return false;
        }
        let Some(region_end) = (mbi.BaseAddress as u64).checked_add(mbi.RegionSize as u64) else {
            return false;
        };
        if region_end <= at {
            return false;
        }
        at = region_end.min(end);
    }
    true
}

/// The exact frame shape of the bounds ctor fault (`title+0x500dbee`):
/// returns `(this, bad, child)` when every register, stack slot and child
/// field matches the crash. Read-only.
fn bounds_shape(context: &CONTEXT, base: usize) -> Option<(u64, u64, u64)> {
    let rdx = context.Rdx;
    let rbx = context.Rbx;
    let rcx = context.Rcx;
    let rdi = context.Rdi;
    let rsp = context.Rsp;
    let rsi = context.Rsi;
    let r8 = context.R8;
    let r9 = context.R9;
    if rdx != rbx || rcx != rdi || rcx != rsp.checked_add(0x68)? {
        return None;
    }
    if read_qword(rcx.checked_add(8)?)? != rdx {
        return None;
    }
    if rsi != (r9 & 0xffff_ffff) {
        return None;
    }
    let base = base as u64;
    if read_qword(rsp.checked_add(0x38)?)? != base.checked_add(BOUNDS_RETURN_INNER as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0xc8)?)? != base.checked_add(BOUNDS_RETURN_OUTER as u64)? {
        return None;
    }
    let child = read_qword(rsp.checked_add(0xb0)?)?;
    if read_qword(child.checked_add(0x10)?)? != rdx {
        return None;
    }
    if (r8 as u32) != read_u32(child.checked_add(0xf8)?)? {
        return None;
    }
    if (r9 as u32) != read_u32(child.checked_add(0x24)?)? {
        return None;
    }
    Some((rcx, rdx, child))
}

/// The exact frame shape of the vertex feed fault (`title+0x4dd4463`):
/// returns `(bad, entry)` when the entry loop and caller stack slots match.
/// Read-only.
fn feed_shape(context: &CONTEXT, base: usize) -> Option<(u64, u64)> {
    let r15 = context.R15;
    let rsi = context.Rsi;
    let rsp = context.Rsp;
    let r12 = context.R12;
    if r15 & 0x7 != 0 {
        return None;
    }
    let end = read_qword(rsp.checked_add(0x58)?)?;
    if rsi < MIN_VALID_ADDRESS || end < rsi.checked_add(0x10)? || (end - rsi) % 0x10 != 0 {
        return None;
    }
    if read_qword(rsi)? != r15 {
        return None;
    }
    let index = (read_u32(rsi.checked_add(0xc)?)? & 0xffff) as u64;
    if r12 != index {
        return None;
    }
    let ret = read_qword(rsp.checked_add(0x168)?)?;
    let base = base as u64;
    if ret != base.checked_add(FEED_RETURN_A as u64)? && ret != base.checked_add(FEED_RETURN_B as u64)? {
        return None;
    }
    Some((r15, rsi))
}

/// The repaired bounds-call details, after the shape and candidate checks.
struct BoundsFix {
    this: u64,
    child: u64,
    bad: u64,
    repair: Repair,
}

fn bounds_fix(context: &CONTEXT, base: usize) -> Option<BoundsFix> {
    let (this, bad, child) = bounds_shape(context, base)?;
    let repair = repair_candidate(bad, BOUNDS_TWIN_SPAN)?;
    if !writable_range(this.checked_add(8)?, 8) || !writable_range(child.checked_add(0x10)?, 8) {
        return None;
    }
    Some(BoundsFix { this, child, bad, repair })
}

/// The repaired vertex-feed details, after the shape and candidate checks.
struct FeedFix {
    entry: u64,
    bad: u64,
    repair: Repair,
}

fn feed_fix(context: &CONTEXT, base: usize) -> Option<FeedFix> {
    let (bad, entry) = feed_shape(context, base)?;
    let repair = repair_candidate(bad, FEED_TWIN_SPAN)?;
    if !writable_range(entry, 8) {
        return None;
    }
    Some(FeedFix { entry, bad, repair })
}

/// What the handler does for a matching fault.
static GUARD: AtomicPtr<usize> = AtomicPtr::new(null_mut());
/// Repairs made since process start, capped at [`REPAIR_CAP`].
static REPAIRED: AtomicU32 = AtomicU32::new(0);
/// Whether the cap-reached line has been logged.
static CAP_SAID: AtomicBool = AtomicBool::new(false);
/// Serializes install: the pointer is published before registration, taken
/// back when registration fails, and the exception path stays lock-free.
static INSTALL_LOCK: Mutex<()> = Mutex::new(());

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its sites.
    unsafe { handle(info) }
}

/// Puts the twin in the owning slot and registers and resumes the same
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
    // Only reads take this path; writes go on to the crash report.
    if record.ExceptionInformation[0] != 0 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let guard = GUARD.load(Ordering::Acquire);
    if guard.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: stored by `install` for the life of the process.
    let base = unsafe { *guard };
    let rip = context.Rip as usize;
    let faulted = record.ExceptionInformation[1] as u64;
    if rip != base + BOUNDS_SITE && rip != base + FEED_SITE {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if rip == base + BOUNDS_SITE {
        if let Some(fix) = bounds_fix(context, base) {
            let Some(want) = fix.bad.checked_add(0x300) else {
                return EXCEPTION_CONTINUE_SEARCH;
            };
            if faulted != want {
                return EXCEPTION_CONTINUE_SEARCH;
            }
            loop {
                let done = REPAIRED.load(Ordering::Relaxed);
                if done >= REPAIR_CAP {
                    if !CAP_SAID.swap(true, Ordering::Relaxed) {
                        larp_core::deferred_log::log(format_args!(
                            "title bit35: repair cap of {REPAIR_CAP} reached at title+{:#x}, fault goes on",
                            rip.wrapping_sub(base)
                        ));
                    }
                    return EXCEPTION_CONTINUE_SEARCH;
                }
                if REPAIRED
                    .compare_exchange_weak(done, done.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    // SAFETY: both slots were confirmed writable in `bounds_fix`.
                    unsafe {
                        (fix.child.wrapping_add(0x10) as *mut u64).write_unaligned(fix.repair.twin);
                        (fix.this.wrapping_add(8) as *mut u64).write_unaligned(fix.repair.twin);
                    }
                    context.Rdx = fix.repair.twin;
                    context.Rbx = fix.repair.twin;
                    let n = done.saturating_add(1);
                    if n <= 8 || n.is_power_of_two() {
                        larp_core::deferred_log::log(format_args!(
                            "title bit35: repaired child bounds source pointer at title+{:#x} ({n}/{REPAIR_CAP}): tid={} bad={:#x} twin={:#x} bit35_was_{} this={:#x} child={:#x}",
                            rip.wrapping_sub(base),
                            unsafe { GetCurrentThreadId() },
                            fix.bad,
                            fix.repair.twin,
                            if fix.repair.bit35_was_clear { "clear" } else { "set" },
                            fix.this,
                            fix.child
                        ));
                    }
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
        }
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if let Some(fix) = feed_fix(context, base) {
        let Some(want) = fix.bad.checked_add(0x130) else {
            return EXCEPTION_CONTINUE_SEARCH;
        };
        if faulted != want {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        loop {
            let done = REPAIRED.load(Ordering::Relaxed);
            if done >= REPAIR_CAP {
                if !CAP_SAID.swap(true, Ordering::Relaxed) {
                    larp_core::deferred_log::log(format_args!(
                        "title bit35: repair cap of {REPAIR_CAP} reached at title+{:#x}, fault goes on",
                        rip.wrapping_sub(base)
                    ));
                }
                return EXCEPTION_CONTINUE_SEARCH;
            }
            if REPAIRED
                .compare_exchange_weak(done, done.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
            {
                // SAFETY: the entry slot was confirmed writable in `feed_fix`.
                unsafe {
                    (fix.entry as *mut u64).write_unaligned(fix.repair.twin);
                }
                context.R15 = fix.repair.twin;
                let n = done.saturating_add(1);
                if n <= 8 || n.is_power_of_two() {
                    larp_core::deferred_log::log(format_args!(
                        "title bit35: repaired vertex feed entry pointer at title+{:#x} ({n}/{REPAIR_CAP}): tid={} bad={:#x} twin={:#x} bit35_was_{} entry={:#x}",
                        rip.wrapping_sub(base),
                        unsafe { GetCurrentThreadId() },
                        fix.bad,
                        fix.repair.twin,
                        if fix.repair.bit35_was_clear { "clear" } else { "set" },
                        fix.entry
                    ));
                }
                return EXCEPTION_CONTINUE_EXECUTION;
            }
        }
    }
    EXCEPTION_CONTINUE_SEARCH
}

/// What [`install`] did, for tests and logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Install {
    /// The bytes matched and the handler is registered.
    Done,
    /// A handler was registered before; nothing changed.
    AlreadyInstalled,
    /// The bytes did not match: nothing was registered (fail closed).
    ImageMismatch(SiteMismatch),
    /// The system did not register the handler.
    RegistrationFailed,
}

/// The four byte checks, by name and offset in the image.
const CHECKS: [(&str, usize, &[u8]); 4] = [
    ("bounds prologue", BOUNDS_PROLOGUE, &BOUNDS_PROLOGUE_BYTES),
    ("bounds site", BOUNDS_SITE, &BOUNDS_SITE_BYTES),
    ("feed prologue", FEED_PROLOGUE, &FEED_PROLOGUE_BYTES),
    ("feed site", FEED_SITE, &FEED_SITE_BYTES),
];

/// The last offset the four checks reach, checked against the image size.
fn check_end(image_size: usize) -> Result<usize, SiteMismatch> {
    let mut end = 0;
    for &(site, at, bytes) in &CHECKS {
        let Some(to) = at.checked_add(bytes.len()) else {
            return Err(SiteMismatch::OutOfBounds { site, offset: at, need: bytes.len(), have: image_size });
        };
        if to > image_size {
            return Err(SiteMismatch::OutOfBounds { site, offset: at, need: bytes.len(), have: image_size });
        }
        end = end.max(to);
    }
    Ok(end)
}

fn check_bytes(image: &[u8]) -> Result<(), SiteMismatch> {
    check_named_sites(image, &CHECKS)
}

/// Checks the mapped image at `base` for the four expected code places.
///
/// # Safety
/// `base` is the base of a mapped image of `image_size` bytes.
unsafe fn check_mapped(base: usize, image_size: usize) -> Result<(), SiteMismatch> {
    let end = check_end(image_size)?;
    // SAFETY: by the function contract, `base` is mapped for `image_size`
    // bytes and `end <= image_size`.
    let image = unsafe { std::slice::from_raw_parts(base as *const u8, end) };
    check_bytes(image)
}

/// Places the bit-35 pointer repair in the image at `base`, whose original
/// BLAKE3 is `hash`, unless `LARP_TITLE_BIT35_GUARD=0`.
///
/// # Safety
/// The image is mapped at `base`, stays so, and no title thread runs yet.
pub unsafe fn install(hash: &str, base: usize, image_size: usize) {
    const WITHOUT: &str = "pointers that lost bit 35 keep ending the run at title+0x500dbee / +0x4dd4463";
    if larp_core::switch::asked(SWITCH) == Some(false) {
        tracing::info!("title bit35: the title's code stays as it is ({SWITCH}=0); {WITHOUT}");
        return;
    }
    if hash != BUILD {
        tracing::debug!("title bit35: another build; {WITHOUT}");
        return;
    }
    match unsafe { check_mapped(base, image_size) } {
        Ok(()) => {}
        Err(why) => {
            tracing::warn!("title bit35: {why}; {WITHOUT}");
            return;
        }
    }
    let guard = Box::into_raw(Box::new(base));
    let _lock = INSTALL_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if GUARD.compare_exchange(null_mut(), guard, Ordering::AcqRel, Ordering::Acquire).is_err() {
        // SAFETY: ours, never stored.
        drop(unsafe { Box::from_raw(guard) });
        tracing::debug!("title bit35: guard already in place");
        return;
    }
    // SAFETY: the handler reads only validated memory and changes the
    // context only for its two sites.
    if unsafe { AddVectoredExceptionHandler(1, Some(on_fault)) }.is_null() {
        GUARD.store(null_mut(), Ordering::Release);
        // SAFETY: ours, and no longer stored.
        drop(unsafe { Box::from_raw(guard) });
        tracing::warn!("title bit35: the system did not register the exception handler; {WITHOUT}");
        return;
    }
    tracing::info!(
        "hook: title bit-35 pointer repair placed (title+{:#x}, title+{:#x})",
        BOUNDS_SITE,
        FEED_SITE
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `stack` and `child` stand in for title memory: any committed heap
    /// allocation passes `readable_range` / `writable_range`.
    fn put_q(buf: &mut [u8], at: usize, value: u64) {
        buf[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn put_d(buf: &mut [u8], at: usize, value: u32) {
        buf[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn candidate_needs_reserved_bad_and_readable_twin() {
        let reserved = |addr: u64, _len: usize| addr == 0x5_2ce56540;
        let readable = |addr: u64, _len: usize| addr == 0xd_2ce56540;
        assert_eq!(
            repair_candidate_with(0x5_2ce56540, 0x304, reserved, readable),
            Some(Repair { twin: 0xd_2ce56540, bit35_was_clear: true })
        );
        assert_eq!(repair_candidate_with(0x5_2ce56540, 0x304, |_, _| false, readable), None);
        assert_eq!(repair_candidate_with(0x5_2ce56540, 0x304, reserved, |_, _| false), None);
        assert_eq!(repair_candidate_with(0xffff, 0x304, reserved, readable), None);
        // Bit 35 set in the bad value: the twin clears it.
        assert_eq!(
            repair_candidate_with(0xd_2ce56540, 0x304, |a, _| a == 0xd_2ce56540, |a, _| a == 0x5_2ce56540),
            Some(Repair { twin: 0x5_2ce56540, bit35_was_clear: false })
        );
    }

    #[test]
    fn committed_heap_is_not_the_reserved_arena() {
        let buf = vec![0u8; 0x400];
        let at = buf.as_ptr() as u64;
        assert!(readable_range(at, 0x304));
        assert!(!reserved_private(at, 0x304));
        assert_eq!(repair_candidate(at, 0x304), None);
    }

    #[test]
    fn the_code_checks_name_the_expected_tables_and_reject_any_difference() {
        assert_eq!(CHECKS[0], ("bounds prologue", BOUNDS_PROLOGUE, BOUNDS_PROLOGUE_BYTES.as_slice()));
        assert_eq!(CHECKS[1], ("bounds site", BOUNDS_SITE, BOUNDS_SITE_BYTES.as_slice()));
        assert_eq!(CHECKS[2], ("feed prologue", FEED_PROLOGUE, FEED_PROLOGUE_BYTES.as_slice()));
        assert_eq!(CHECKS[3], ("feed site", FEED_SITE, FEED_SITE_BYTES.as_slice()));
        // The same byte tables, at relocated offsets in a small image.
        let mut image = vec![0u8; 0x80];
        let sites: [(&str, usize, &[u8]); 4] = [
            ("bounds prologue", 0x00, BOUNDS_PROLOGUE_BYTES.as_slice()),
            ("bounds site", 0x10, BOUNDS_SITE_BYTES.as_slice()),
            ("feed prologue", 0x28, FEED_PROLOGUE_BYTES.as_slice()),
            ("feed site", 0x40, FEED_SITE_BYTES.as_slice()),
        ];
        for &(_, at, bytes) in &sites {
            image[at..at + bytes.len()].copy_from_slice(bytes);
        }
        assert_eq!(check_named_sites(&image, &sites), Ok(()));
        for (name, at, bytes) in sites {
            for i in 0..bytes.len() {
                let mut changed = image.clone();
                changed[at + i] ^= 0x01;
                assert_eq!(
                    check_named_sites(&changed, &sites),
                    Err(SiteMismatch::Byte {
                        site: name,
                        offset: at + i,
                        expected: bytes[i],
                        found: bytes[i] ^ 0x01,
                    }),
                    "{name} byte {i}"
                );
            }
        }
        assert_eq!(
            check_end(BOUNDS_SITE + BOUNDS_SITE_BYTES.len() - 1),
            Err(SiteMismatch::OutOfBounds {
                site: "bounds site",
                offset: BOUNDS_SITE,
                need: BOUNDS_SITE_BYTES.len(),
                have: BOUNDS_SITE + BOUNDS_SITE_BYTES.len() - 1,
            })
        );
    }

    fn bounds_context(stack: &mut [u8], child: &mut [u8], base: usize) -> CONTEXT {
        let rsp = stack.as_mut_ptr() as u64;
        let child_at = child.as_mut_ptr() as u64;
        let bad = 0x5_2ce56540u64;
        put_q(stack, 0x38, (base + BOUNDS_RETURN_INNER) as u64);
        put_q(stack, 0xc8, (base + BOUNDS_RETURN_OUTER) as u64);
        put_q(stack, 0x68 + 8, bad); // [this+8] = rdx
        put_q(stack, 0xb0, child_at);
        put_q(child, 0x10, bad);
        put_d(child, 0xf8, 0x11);
        put_d(child, 0x24, 0x20012);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rdx = bad;
        context.Rbx = bad;
        context.Rcx = rsp + 0x68;
        context.Rdi = rsp + 0x68;
        context.Rsp = rsp;
        context.R8 = 0x11;
        context.R9 = 0x20012;
        context.Rsi = 0x20012;
        context
    }

    #[test]
    fn bounds_shape_accepts_the_crash_frame_and_rejects_changes() {
        let base = 0x7FFA_7C9F_0000usize;
        let mut stack = vec![0u8; 0x100];
        let mut child = vec![0u8; 0x100];
        let mut context = bounds_context(&mut stack, &mut child, base);
        let child_at = child.as_ptr() as u64;
        let expected = (context.Rcx, context.Rdx, child_at);
        assert_eq!(bounds_shape(&context, base), Some(expected));
        // A wrong register, return address or child field rejects.
        context.Rcx += 8;
        assert_eq!(bounds_shape(&context, base), None);
        let mut stack2 = vec![0u8; 0x100];
        let mut child2 = vec![0u8; 0x100];
        let mut context = bounds_context(&mut stack2, &mut child2, base);
        put_q(&mut stack2, 0x38, 0);
        assert_eq!(bounds_shape(&context, base), None);
        let mut stack3 = vec![0u8; 0x100];
        let mut child3 = vec![0u8; 0x100];
        let context = bounds_context(&mut stack3, &mut child3, base);
        put_d(&mut child3, 0x24, 0x20013);
        assert_eq!(bounds_shape(&context, base), None);
        let mut stack4 = vec![0u8; 0x100];
        let mut child4 = vec![0u8; 0x100];
        let context = bounds_context(&mut stack4, &mut child4, base);
        assert_eq!(bounds_shape(&context, base), Some((context.Rcx, context.Rdx, child4.as_ptr() as u64)));
        // The twin must be reserved-private and readable.
        assert!(repair_candidate(context.Rdx, BOUNDS_TWIN_SPAN).is_none());
    }

    fn feed_context(stack: &mut [u8], entry: &mut [u8], base: usize) -> CONTEXT {
        let rsp = stack.as_mut_ptr() as u64;
        let entry_at = entry.as_mut_ptr() as u64;
        let bad = 0x6_be6737d0u64;
        put_q(stack, 0x58, entry_at + 0x10);
        put_q(stack, 0x168, (base + FEED_RETURN_A) as u64);
        put_q(entry, 0, bad);
        put_d(entry, 0xc, 0x3b);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.R15 = bad;
        context.Rsi = entry_at;
        context.Rsp = rsp;
        context.R12 = 0x3b;
        context
    }

    #[test]
    fn feed_shape_accepts_the_crash_frame_and_rejects_changes() {
        let base = 0x7FFA_7C9F_0000usize;
        let mut stack = vec![0u8; 0x180];
        let mut entry = vec![0u8; 0x10];
        let context = feed_context(&mut stack, &mut entry, base);
        let entry_at = entry.as_ptr() as u64;
        assert_eq!(feed_shape(&context, base), Some((context.R15, entry_at)));
        // Return address B is accepted too.
        put_q(&mut stack, 0x168, (base + FEED_RETURN_B) as u64);
        assert_eq!(feed_shape(&context, base), Some((context.R15, entry_at)));
        // Wrong record, unaligned pointer, misaligned end and wrong index reject.
        put_q(&mut stack, 0x168, (base + FEED_RETURN_B + 1) as u64);
        assert_eq!(feed_shape(&context, base), None);
        let mut stack2 = vec![0u8; 0x180];
        let mut entry2 = vec![0u8; 0x10];
        let mut context = feed_context(&mut stack2, &mut entry2, base);
        context.R15 += 1;
        assert_eq!(feed_shape(&context, base), None);
        let mut stack3 = vec![0u8; 0x180];
        let mut entry3 = vec![0u8; 0x10];
        let context = feed_context(&mut stack3, &mut entry3, base);
        put_q(&mut stack3, 0x58, entry3.as_ptr() as u64 + 0x18);
        assert_eq!(feed_shape(&context, base), None);
        let mut stack4 = vec![0u8; 0x180];
        let mut entry4 = vec![0u8; 0x10];
        let context = feed_context(&mut stack4, &mut entry4, base);
        put_d(&mut entry4, 0xc, 0x3c);
        assert_eq!(feed_shape(&context, base), None);
        assert!(repair_candidate(context.R15, FEED_TWIN_SPAN).is_none());
    }
}
