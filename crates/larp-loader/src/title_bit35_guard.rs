//! Pointers of the title that flipped bit 35 (`0x8_0000_0000`) at three
//! observed crash sites, repaired where a committed twin proves the value.
//!
//! Three crashes after long runs faulted inside the title reading a reserved,
//! never-committed address (all on worker threads; B33 `title+0x500dbee`,
//! B34 `title+0x4dd4463`, B36 rerun `title+0x229624`). In each minidump the
//! bad pointer was a live heap pointer with bit 35 cleared (`ptr - 0x8_0000_0000`):
//! B33's `rdx` `0x5_2ce56540` against the caller's own parent `0xd_2ce56540`,
//! B34's `r15` `0x6_be6737d0` against the `0xe_be6737d0` that 75 neighbouring
//! entries of the same vertex-feed list use, and the flush worker's `rax`
//! `0x6_8f065520` against the slot's own `0xe_8f065520`. This is the
//! single-bit-35 pointer family already recorded (T-321, T-582), not a ring
//! lifetime bug.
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
//! **Flush worker (`title+0x229624`)**: `cmp byte [rax+0x411], 1` reads a
//! state byte of the slot's second shared sub-object; `rax` was loaded from
//! the `+0x90` handle of the scene object `r14` (`title+0x22961d`), a
//! 16-byte copy of the slot's `+0x50/+0x58` handle pair (`+0x50` is the
//! other handle, matched against `[r14+0x88]`). The slot's own `[rbx+0x58]`
//! still holds the bit-35 twin. Entry chain: `0x2215ea0` thread, `0x221c1f0`
//! worker loop, `0x2570310` dispatcher (`call [rsi+0x30]`), thunk
//! `0x3d770b0` (`mov rcx, [0xa943760]; jmp 0x50ec270`), flush job
//! `title+0x50ec270` (`call 0x229490`), scene refresh `title+0x229490`.
//!
//! The handler recognizes only an access violation at those three instructions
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

/// Flush-worker scene refresh (`title+0x229490..0x2297d9`) prologue and site.
const FLUSH_PROLOGUE: usize = 0x22_9490;
const FLUSH_PROLOGUE_BYTES: [u8; 21] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x58, 0xc5, 0xf8, 0x29, 0x74, 0x24,
];
const FLUSH_SITE: usize = 0x22_9624;
const FLUSH_SITE_BYTES: [u8; 15] = [
    0x80, 0xb8, 0x11, 0x04, 0x00, 0x00, 0x01, 0x41, 0x8a, 0x86, 0x71, 0x02, 0x00, 0x00, 0x75,
];
/// `mov rax, [r14+0x90]` just before the fault (`title+0x22961d`).
const FLUSH_LOAD: usize = 0x22_961d;
const FLUSH_LOAD_BYTES: [u8; 7] = [0x49, 0x8b, 0x86, 0x90, 0x00, 0x00, 0x00];
/// The flush job's `call 0x229490` (`title+0x50ec2e6`).
const FLUSH_CALL: usize = 0x50ec_2e6;
const FLUSH_CALL_BYTES: [u8; 5] = [0xe8, 0xa5, 0xd1, 0x13, 0xfb];
/// The dispatcher's `call [rsi+0x30]` (`title+0x257035b`).
const FLUSH_DISPATCH: usize = 0x2570_35b;
const FLUSH_DISPATCH_BYTES: [u8; 3] = [0xff, 0x56, 0x30];
/// The dispatch thunk `mov rcx, [0xa943760]; jmp 0x50ec270` (`title+0x3d770b0`).
const FLUSH_THUNK: usize = 0x3d77_0b0;
const FLUSH_THUNK_BYTES: [u8; 12] = [0x48, 0x8b, 0x0d, 0xa9, 0xc6, 0xbc, 0x06, 0xe9, 0xb4, 0x51, 0x37, 0x01];
/// Return addresses of the three callers at `[rsp+0x98]`, `+0x148`, `+0x198`.
const FLUSH_RETURN_INNER: usize = 0x50ec_2eb;
const FLUSH_RETURN_JOB: usize = 0x2570_35e;
const FLUSH_RETURN_LOOP: usize = 0x221c_29c;
/// The faulting read is `[rax+0x411]` (a byte); the twin must cover it.
const FLUSH_TWIN_SPAN: usize = 0x412;

/// Pool-owner release leaf (`title+0x4dd1df0`) and its write site: a NULL
/// slot that lost `0` and gained bit 35 (`0x8000_0000_0`) is written as an
/// object `[rcx+0x1c0]`; repaired by clearing the slot and returning as the
/// destroy call's empty branch would (T-761).
const POOL_LEAF: usize = 0x4dd_1df0;
const POOL_LEAF_BYTES: [u8; 25] = [
    0x31, 0xc0, 0x48, 0xc7, 0x81, 0xc0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0x81, 0xd0, 0x01, 0x00, 0x00, 0x89,
    0x81, 0xc8, 0x01, 0x00, 0x00,
];
const POOL_SITE: usize = 0x4dd_1df2;
const POOL_SITE_BYTES: [u8; 23] = [
    0x48, 0xc7, 0x81, 0xc0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x89, 0x81, 0xd0, 0x01, 0x00, 0x00, 0x89, 0x81, 0xc8,
    0x01, 0x00, 0x00,
];
const POOL_DESTROY: usize = 0x4dd_1c20;
const POOL_DESTROY_BYTES: [u8; 24] = [
    0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x85, 0xc9, 0x75, 0x06, 0x48, 0x83, 0xc4, 0x20, 0x5e, 0xc3, 0x48, 0x89, 0xce, 0xe8,
    0xb8, 0x01, 0x00, 0x00,
];
const POOL_ARRAY: usize = 0x4dd_1b90;
const POOL_ARRAY_BYTES: [u8; 18] = [
    0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xce, 0x48, 0x8b, 0x09, 0xe8, 0x7e, 0x00, 0x00, 0x00,
];
const POOL_CLEAR: usize = 0x4db_66c0;
const POOL_CLEAR_BYTES: [u8; 18] = [
    0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xce, 0xe8, 0xc3, 0xb4, 0x01, 0x00, 0x48, 0x8b, 0x4e, 0x08, 0xe8,
];
const POOL_HANDLER: usize = 0x504_e610;
const POOL_HANDLER_BYTES: [u8; 16] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x08, 0x01, 0x00, 0x00,
];
const POOL_RET_LEAF: usize = 0x4dd_1c38;
const POOL_RET_DESTROY: usize = 0x4dd_1ba2;
const POOL_RET_ARRAY: usize = 0x4db_66cd;
const POOL_RET_HANDLER: usize = 0x504_e656;

/// Release-element leaf (`title+0x5376d50`) and its read site (T-768): a
/// hash node's element-array base lost bit 35; repaired by writing the
/// twin back into `[node+0x10]` and resuming the same read.
const RELEASE_LEAF: usize = 0x537_6d50;
const RELEASE_LEAF_BYTES: [u8; 35] = [0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xce, 0x8b, 0x09, 0x85, 0xc9, 0x74, 0x05, 0xe8, 0x9d, 0xd8, 0x34, 0xfb, 0xc7, 0x06, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x46, 0x04, 0x00, 0x48, 0x83, 0xc4, 0x20, 0x5e, 0xc3];
const RELEASE_SITE: usize = 0x537_6d58;
const RELEASE_SITE_BYTES: [u8; 17] = [0x8b, 0x09, 0x85, 0xc9, 0x74, 0x05, 0xe8, 0x9d, 0xd8, 0x34, 0xfb, 0xc7, 0x06, 0x00, 0x00, 0x00, 0x00];
const RELEASE_CALLER: usize = 0xab_ec90;
const RELEASE_CALLER_BYTES: [u8; 16] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x28, 0x44, 0x8b, 0x0d, 0x38, 0x0a, 0x12, 0x07];
const RELEASE_LOOP: usize = 0xab_ece1;
const RELEASE_LOOP_BYTES: [u8; 12] = [0x48, 0x8b, 0x4e, 0x10, 0x48, 0x01, 0xd9, 0xe8, 0x63, 0x80, 0x8b, 0x04];
const RELEASE_DRAIN: usize = 0xab_eb20;
const RELEASE_DRAIN_BYTES: [u8; 16] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30, 0x0f, 0xb7, 0x05, 0x72, 0xf0, 0x10, 0x0a, 0x48, 0x85];
const RELEASE_STEP: usize = 0x63_e6a;
const RELEASE_STEP_BYTES: [u8; 14] = [0x48, 0x8d, 0x4b, 0x0f, 0x48, 0x89, 0xda, 0x48, 0x83, 0xe1, 0xf0, 0xff, 0x53, 0x50];
const RELEASE_RET_CALLER: usize = 0xab_eced;
const RELEASE_RET_DRAIN: usize = 0xab_ebac;
const RELEASE_RET_CB: usize = 0xab_e303;
const RELEASE_RET_STEP: usize = 0x63_e78;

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

/// The exact frame shape of the flush-worker fault (`title+0x229624`):
/// returns `(a, bad, slot)` when the scene object's copied handle, the
/// slot's own twin handle and the three return addresses match the crash.
/// Read-only.
fn flush_shape(context: &CONTEXT, base: usize) -> Option<(u64, u64, u64)> {
    let a = context.R14;
    let bad = context.Rax;
    let slot = context.Rbx;
    let rsi = context.Rsi;
    if a & 0x7 != 0 || slot & 0x7 != 0 {
        return None;
    }
    if !readable_range(a, 0xa0) || !readable_range(slot, 0x60) {
        return None;
    }
    if context.Rdi != rsi.checked_add(8)? || !readable_range(rsi, 8) {
        return None;
    }
    if read_qword(a.checked_add(0x90)?)? != bad {
        return None;
    }
    if read_qword(a.checked_add(0x98)?)? != slot {
        return None;
    }
    if read_qword(a.checked_add(0x88)?)? != read_qword(slot.checked_add(0x50)?)? {
        return None;
    }
    let rsp = context.Rsp;
    let base = base as u64;
    if read_qword(rsp.checked_add(0x98)?)? != base.checked_add(FLUSH_RETURN_INNER as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x148)?)? != base.checked_add(FLUSH_RETURN_JOB as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x198)?)? != base.checked_add(FLUSH_RETURN_LOOP as u64)? {
        return None;
    }
    Some((a, bad, slot))
}

/// The repaired flush-worker details, after the shape and candidate checks.
struct FlushFix {
    a: u64,
    slot: u64,
    bad: u64,
    repair: Repair,
}

impl FlushFix {
    /// Puts the twin back into the scene object's `+0x90` handle and into
    /// `rax`; the caller then resumes the same instruction.
    fn apply(&self, context: &mut CONTEXT) {
        // SAFETY: `flush_fix` confirmed the slot at `a+0x90` is writable.
        unsafe {
            (self.a.wrapping_add(0x90) as *mut u64).write_unaligned(self.repair.twin);
        }
        context.Rax = self.repair.twin;
    }
}

fn flush_fix_with(
    context: &CONTEXT,
    base: usize,
    candidate: impl FnOnce(u64, usize) -> Option<Repair>,
) -> Option<FlushFix> {
    let (a, bad, slot) = flush_shape(context, base)?;
    let repair = candidate(bad, FLUSH_TWIN_SPAN)?;
    if read_qword(slot.checked_add(0x58)?)? != repair.twin {
        return None;
    }
    if !writable_range(a.checked_add(0x90)?, 8) {
        return None;
    }
    Some(FlushFix { a, slot, bad, repair })
}

fn flush_fix(context: &CONTEXT, base: usize) -> Option<FlushFix> {
    flush_fix_with(context, base, repair_candidate)
}

/// The exact frame shape of the pool-owner leaf fault (`title+0x4dd1df2`):
/// returns `(slot, data, rbx)` when the slot, owner chain and four return
/// addresses match. Read-only.
fn pool_shape(context: &CONTEXT, base: usize) -> Option<(u64, u64, u64)> {
    let rsp = context.Rsp;
    if rsp & 7 != 0 || !readable_range(rsp, 0xa8) {
        return None;
    }
    if context.Rcx != BIT35 || context.Rsi != BIT35 {
        return None;
    }
    let base = base as u64;
    if read_qword(rsp)? != base.checked_add(POOL_RET_LEAF as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x30)?)? != base.checked_add(POOL_RET_DESTROY as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x70)?)? != base.checked_add(POOL_RET_ARRAY as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0xa0)?)? != base.checked_add(POOL_RET_HANDLER as u64)? {
        return None;
    }
    let slot = read_qword(rsp.checked_add(0x28)?)?;
    if slot & 7 != 0 || !readable_range(slot, 0x30) || !writable_range(slot, 8) {
        return None;
    }
    if read_qword(slot)? != BIT35 || read_qword(rsp.checked_add(0x68)?)? != slot {
        return None;
    }
    let data = read_qword(slot.checked_add(8)?)?;
    if data != 0 && !readable_range(data, 8) {
        return None;
    }
    let rbx = context.Rbx;
    if rbx & 7 != 0 || !readable_range(rbx, 0x58) || read_qword(rsp.checked_add(0x58)?)? != rbx {
        return None;
    }
    let owner = read_qword(rbx.checked_add(0x40)?)?;
    if owner.checked_add(0x18)? != slot {
        return None;
    }
    if (read_u32(rbx.checked_add(0x50)?)? & 0xff) != 1 {
        return None;
    }
    Some((slot, data, rbx))
}

/// The repaired pool-owner details, after the shape check.
struct PoolFix {
    slot: u64,
    data: u64,
    rbx: u64,
}

impl PoolFix {
    /// Clears the slot to its healthy NULL, sets the registers the destroy
    /// call's empty branch would leave and returns to the caller at
    /// `[rsp+0x30]` (`title+0x4dd1ba2`) skipping the leaf frame.
    fn apply(&self, context: &mut CONTEXT) {
        let ret = read_qword(context.Rsp.wrapping_add(0x30)).unwrap_or(0);
        // SAFETY: `pool_shape` confirmed the slot is writable for 8 bytes.
        unsafe {
            (self.slot as *mut u64).write_unaligned(0);
        }
        context.Rsi = self.slot;
        context.Rax = 0;
        context.Rcx = 0;
        context.Rsp = context.Rsp.wrapping_add(0x38);
        context.Rip = ret;
    }
}

fn pool_fix(context: &CONTEXT, base: usize) -> Option<PoolFix> {
    let (slot, data, rbx) = pool_shape(context, base)?;
    Some(PoolFix { slot, data, rbx })
}

/// The exact frame shape of the release-element fault (`title+0x5376d58`):
/// returns `(node, bad, count)` when the hash node, element loop and four
/// return addresses match. Read-only.
fn release_shape(context: &CONTEXT, base: usize) -> Option<(u64, u64, u32)> {
    let rcx = context.Rcx;
    let rsp = context.Rsp;
    if rcx != context.Rsi || rsp & 7 != 0 || !readable_range(rsp, 0x100) {
        return None;
    }
    if context.Rbx != 0 || context.R14 != 0 || rcx & 7 != 0 || rcx & BIT35 != 0 {
        return None;
    }
    let base = base as u64;
    if read_qword(rsp.checked_add(0x28)?)? != base.checked_add(RELEASE_RET_CALLER as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x78)?)? != base.checked_add(RELEASE_RET_DRAIN as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0xc8)?)? != base.checked_add(RELEASE_RET_CB as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0xf8)?)? != base.checked_add(RELEASE_RET_STEP as u64)? {
        return None;
    }
    let node = read_qword(rsp.checked_add(0x20)?)?;
    if node & 7 != 0 || !readable_range(node, 0x20) || !writable_range(node.checked_add(0x10)?, 8) {
        return None;
    }
    if read_qword(node.checked_add(0x10)?)? != rcx {
        return None;
    }
    let key = context.R8 as u32;
    if read_u32(node)? != key {
        return None;
    }
    let count = read_u32(node.checked_add(0xc)?)?;
    if count == 0 || count > 0x100 || read_u32(node.checked_add(8)?)? != count {
        return None;
    }
    let next = read_qword(node.checked_add(0x18)?)?;
    if next != 0 && !readable_range(next, 0x20) {
        return None;
    }
    let r9 = context.R9 as u32;
    if !(0x100..=0x1_0000).contains(&r9) {
        return None;
    }
    let rdx = context.Rdx as u32;
    if rdx >= r9 || key % r9 != rdx {
        return None;
    }
    if context.R10 & 7 != 0 || !readable_range(context.R10.checked_add(u64::from(rdx).checked_mul(8)?)?, 8) {
        return None;
    }
    if context.Rdi != rsp.checked_add(0xac)? || read_u32(context.Rdi)? != key {
        return None;
    }
    Some((node, rcx, count))
}

/// The repaired release-element details, after the shape and candidate checks.
struct ReleaseFix {
    node: u64,
    bad: u64,
    key: u32,
    count: u32,
    repair: Repair,
}

impl ReleaseFix {
    /// Puts the twin back into `[node+0x10]` and into `rcx`/`rsi`; the
    /// caller then resumes the same read.
    fn apply(&self, context: &mut CONTEXT) {
        // SAFETY: `release_shape` confirmed `node+0x10` is writable.
        unsafe {
            (self.node.wrapping_add(0x10) as *mut u64).write_unaligned(self.repair.twin);
        }
        context.Rcx = self.repair.twin;
        context.Rsi = self.repair.twin;
    }
}

fn release_fix_with(
    context: &CONTEXT,
    base: usize,
    candidate: impl FnOnce(u64, usize) -> Option<Repair>,
) -> Option<ReleaseFix> {
    let (node, bad, count) = release_shape(context, base)?;
    let span = (count as usize).checked_mul(8)?;
    let repair = candidate(bad, span)?;
    if repair.twin & 0xf != 0 || !writable_range(repair.twin, span) {
        return None;
    }
    Some(ReleaseFix { node, bad, key: context.R8 as u32, count, repair })
}

fn release_fix(context: &CONTEXT, base: usize) -> Option<ReleaseFix> {
    release_fix_with(context, base, repair_candidate)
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
    let guard = GUARD.load(Ordering::Acquire);
    if guard.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: stored by `install` for the life of the process.
    let base = unsafe { *guard };
    let rip = context.Rip as usize;
    let faulted = record.ExceptionInformation[1] as u64;
    // Reads at the three read sites; writes only at the pool-owner leaf.
    let is_write = record.ExceptionInformation[0] != 0;
    if is_write != (rip == base + POOL_SITE) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if rip != base + BOUNDS_SITE && rip != base + FEED_SITE && rip != base + FLUSH_SITE && rip != base + POOL_SITE && rip != base + RELEASE_SITE {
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
    if rip == base + FLUSH_SITE {
        if let Some(fix) = flush_fix(context, base) {
            let Some(want) = fix.bad.checked_add(0x411) else {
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
                    fix.apply(context);
                    let n = done.saturating_add(1);
                    if n <= 8 || n.is_power_of_two() {
                        larp_core::deferred_log::log(format_args!(
                            "title bit35: repaired flush-worker handle pointer at title+{:#x} ({n}/{REPAIR_CAP}): tid={} site=flush bad={:#x} twin={:#x} bit35_was_{} a={:#x} slot={:#x}",
                            rip.wrapping_sub(base),
                            unsafe { GetCurrentThreadId() },
                            fix.bad,
                            fix.repair.twin,
                            if fix.repair.bit35_was_clear { "clear" } else { "set" },
                            fix.a,
                            fix.slot
                        ));
                    }
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
        }
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if rip == base + POOL_SITE {
        if let Some(fix) = pool_fix(context, base) {
            if faulted != BIT35.wrapping_add(0x1c0) {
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
                    fix.apply(context);
                    let n = done.saturating_add(1);
                    if n <= 8 || n.is_power_of_two() {
                        larp_core::deferred_log::log(format_args!(
                            "title bit35: repaired pool-owner slot at title+{:#x} ({n}/{REPAIR_CAP}): tid={} bad={:#x} twin=null slot={:#x} data={:#x} rbx={:#x}",
                            rip.wrapping_sub(base),
                            unsafe { GetCurrentThreadId() },
                            BIT35,
                            fix.slot,
                            fix.data,
                            fix.rbx
                        ));
                    }
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
        }
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if rip == base + RELEASE_SITE {
        if let Some(fix) = release_fix(context, base) {
            if faulted != fix.bad {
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
                    fix.apply(context);
                    let n = done.saturating_add(1);
                    if n <= 8 || n.is_power_of_two() {
                        larp_core::deferred_log::log(format_args!(
                            "title bit35: repaired release-array pointer at title+{:#x} ({n}/{REPAIR_CAP}): tid={} bad={:#x} twin={:#x} bit35_was_{} node={:#x} key={:#x} count={}",
                            rip.wrapping_sub(base),
                            unsafe { GetCurrentThreadId() },
                            fix.bad,
                            fix.repair.twin,
                            if fix.repair.bit35_was_clear { "clear" } else { "set" },
                            fix.node,
                            fix.key as u64,
                            fix.count
                        ));
                    }
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
        }
        return EXCEPTION_CONTINUE_SEARCH;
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

/// The twenty-two byte checks, by name and offset in the image.
const CHECKS: [(&str, usize, &[u8]); 22] = [
    ("bounds prologue", BOUNDS_PROLOGUE, &BOUNDS_PROLOGUE_BYTES),
    ("bounds site", BOUNDS_SITE, &BOUNDS_SITE_BYTES),
    ("feed prologue", FEED_PROLOGUE, &FEED_PROLOGUE_BYTES),
    ("feed site", FEED_SITE, &FEED_SITE_BYTES),
    ("flush prologue", FLUSH_PROLOGUE, &FLUSH_PROLOGUE_BYTES),
    ("flush site", FLUSH_SITE, &FLUSH_SITE_BYTES),
    ("flush load", FLUSH_LOAD, &FLUSH_LOAD_BYTES),
    ("flush call", FLUSH_CALL, &FLUSH_CALL_BYTES),
    ("flush dispatch", FLUSH_DISPATCH, &FLUSH_DISPATCH_BYTES),
    ("flush thunk", FLUSH_THUNK, &FLUSH_THUNK_BYTES),
    ("pool leaf", POOL_LEAF, &POOL_LEAF_BYTES),
    ("pool site", POOL_SITE, &POOL_SITE_BYTES),
    ("pool destroy", POOL_DESTROY, &POOL_DESTROY_BYTES),
    ("pool array", POOL_ARRAY, &POOL_ARRAY_BYTES),
    ("pool clear", POOL_CLEAR, &POOL_CLEAR_BYTES),
    ("pool handler", POOL_HANDLER, &POOL_HANDLER_BYTES),
    ("release leaf", RELEASE_LEAF, &RELEASE_LEAF_BYTES),
    ("release site", RELEASE_SITE, &RELEASE_SITE_BYTES),
    ("release caller", RELEASE_CALLER, &RELEASE_CALLER_BYTES),
    ("release loop", RELEASE_LOOP, &RELEASE_LOOP_BYTES),
    ("release drain", RELEASE_DRAIN, &RELEASE_DRAIN_BYTES),
    ("release step", RELEASE_STEP, &RELEASE_STEP_BYTES),
];

/// The last offset the ten checks reach, checked against the image size.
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

/// Checks the mapped image at `base` for the ten expected code places.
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
    const WITHOUT: &str = "pointers that lost bit 35 keep ending the run at title+0x500dbee / +0x4dd4463 / +0x229624 / +0x4dd1df2 / +0x5376d58";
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
    // context only for its three sites.
    if unsafe { AddVectoredExceptionHandler(1, Some(on_fault)) }.is_null() {
        GUARD.store(null_mut(), Ordering::Release);
        // SAFETY: ours, and no longer stored.
        drop(unsafe { Box::from_raw(guard) });
        tracing::warn!("title bit35: the system did not register the exception handler; {WITHOUT}");
        return;
    }
    tracing::info!(
        "hook: title bit-35 pointer repair placed (title+{:#x}, title+{:#x}, title+{:#x}, title+{:#x}, title+{:#x})",
        BOUNDS_SITE,
        FEED_SITE,
        FLUSH_SITE,
        POOL_SITE,
        RELEASE_SITE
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
        assert_eq!(CHECKS[4], ("flush prologue", FLUSH_PROLOGUE, FLUSH_PROLOGUE_BYTES.as_slice()));
        assert_eq!(CHECKS[5], ("flush site", FLUSH_SITE, FLUSH_SITE_BYTES.as_slice()));
        assert_eq!(CHECKS[6], ("flush load", FLUSH_LOAD, FLUSH_LOAD_BYTES.as_slice()));
        assert_eq!(CHECKS[7], ("flush call", FLUSH_CALL, FLUSH_CALL_BYTES.as_slice()));
        assert_eq!(CHECKS[8], ("flush dispatch", FLUSH_DISPATCH, FLUSH_DISPATCH_BYTES.as_slice()));
        assert_eq!(CHECKS[9], ("flush thunk", FLUSH_THUNK, FLUSH_THUNK_BYTES.as_slice()));
        assert_eq!(CHECKS[10], ("pool leaf", POOL_LEAF, POOL_LEAF_BYTES.as_slice()));
        assert_eq!(CHECKS[11], ("pool site", POOL_SITE, POOL_SITE_BYTES.as_slice()));
        assert_eq!(CHECKS[12], ("pool destroy", POOL_DESTROY, POOL_DESTROY_BYTES.as_slice()));
        assert_eq!(CHECKS[13], ("pool array", POOL_ARRAY, POOL_ARRAY_BYTES.as_slice()));
        assert_eq!(CHECKS[14], ("pool clear", POOL_CLEAR, POOL_CLEAR_BYTES.as_slice()));
        assert_eq!(CHECKS[15], ("pool handler", POOL_HANDLER, POOL_HANDLER_BYTES.as_slice()));
        assert_eq!(CHECKS[16], ("release leaf", RELEASE_LEAF, RELEASE_LEAF_BYTES.as_slice()));
        assert_eq!(CHECKS[17], ("release site", RELEASE_SITE, RELEASE_SITE_BYTES.as_slice()));
        assert_eq!(CHECKS[18], ("release caller", RELEASE_CALLER, RELEASE_CALLER_BYTES.as_slice()));
        assert_eq!(CHECKS[19], ("release loop", RELEASE_LOOP, RELEASE_LOOP_BYTES.as_slice()));
        assert_eq!(CHECKS[20], ("release drain", RELEASE_DRAIN, RELEASE_DRAIN_BYTES.as_slice()));
        assert_eq!(CHECKS[21], ("release step", RELEASE_STEP, RELEASE_STEP_BYTES.as_slice()));
        assert_eq!(CHECKS.len(), 22);
        assert_eq!(FLUSH_SITE_BYTES.as_slice(), &[0x80, 0xb8, 0x11, 0x04, 0x00, 0x00, 0x01, 0x41, 0x8a, 0x86, 0x71, 0x02, 0x00, 0x00, 0x75]);
        // The same byte tables, at relocated offsets in a small image.
        let mut image = vec![0u8; 0x300];
        let sites: [(&str, usize, &[u8]); 22] = [
            ("bounds prologue", 0x00, BOUNDS_PROLOGUE_BYTES.as_slice()),
            ("bounds site", 0x10, BOUNDS_SITE_BYTES.as_slice()),
            ("feed prologue", 0x28, FEED_PROLOGUE_BYTES.as_slice()),
            ("feed site", 0x40, FEED_SITE_BYTES.as_slice()),
            ("flush prologue", 0x60, FLUSH_PROLOGUE_BYTES.as_slice()),
            ("flush site", 0x80, FLUSH_SITE_BYTES.as_slice()),
            ("flush load", 0xA0, FLUSH_LOAD_BYTES.as_slice()),
            ("flush call", 0xC0, FLUSH_CALL_BYTES.as_slice()),
            ("flush dispatch", 0xE0, FLUSH_DISPATCH_BYTES.as_slice()),
            ("flush thunk", 0x100, FLUSH_THUNK_BYTES.as_slice()),
            ("pool leaf", 0x110, POOL_LEAF_BYTES.as_slice()),
            ("pool site", 0x130, POOL_SITE_BYTES.as_slice()),
            ("pool destroy", 0x150, POOL_DESTROY_BYTES.as_slice()),
            ("pool array", 0x170, POOL_ARRAY_BYTES.as_slice()),
            ("pool clear", 0x190, POOL_CLEAR_BYTES.as_slice()),
            ("pool handler", 0x1B0, POOL_HANDLER_BYTES.as_slice()),
            ("release leaf", 0x1C0, RELEASE_LEAF_BYTES.as_slice()),
            ("release site", 0x1E8, RELEASE_SITE_BYTES.as_slice()),
            ("release caller", 0x200, RELEASE_CALLER_BYTES.as_slice()),
            ("release loop", 0x210, RELEASE_LOOP_BYTES.as_slice()),
            ("release drain", 0x220, RELEASE_DRAIN_BYTES.as_slice()),
            ("release step", 0x230, RELEASE_STEP_BYTES.as_slice()),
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

    /// The crash's slot pair: the first handle `0xe8f0f36d0` (intact) and
    /// the bad second handle `0x68f065520` whose twin is `0xe8f065520`.
    const FLUSH_FIRST: u64 = 0xE8F0_F36D0;
    const FLUSH_BAD: u64 = 0x6_8F065520;

    /// Crash-like flush frame: `a` is the scene object (0x6100-pool entry),
    /// `slot` the 0x88-byte slot record, `this` the container at `rsi`.
    fn flush_context(
        stack: &mut [u8],
        a: &mut [u8],
        slot: &mut [u8],
        this: &mut [u8],
        base: usize,
    ) -> CONTEXT {
        let rsp = stack.as_mut_ptr() as u64;
        let a_at = a.as_ptr() as u64;
        let slot_at = slot.as_ptr() as u64;
        let this_at = this.as_ptr() as u64;
        let twin = FLUSH_BAD ^ BIT35;
        put_q(stack, 0x98, (base + FLUSH_RETURN_INNER) as u64);
        put_q(stack, 0x148, (base + FLUSH_RETURN_JOB) as u64);
        put_q(stack, 0x198, (base + FLUSH_RETURN_LOOP) as u64);
        put_q(a, 0x88, FLUSH_FIRST);
        put_q(a, 0x90, FLUSH_BAD);
        put_q(a, 0x98, slot_at);
        put_q(slot, 0x50, FLUSH_FIRST);
        put_q(slot, 0x58, twin);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.R14 = a_at;
        context.Rax = FLUSH_BAD;
        context.Rbx = slot_at;
        context.Rsi = this_at;
        context.Rdi = this_at + 8;
        context.Rsp = rsp;
        context
    }

    #[test]
    fn flush_shape_accepts_the_crash_frame_and_rejects_changes() {
        let base = 0x7FFA_7C9F_0000usize;
        let mut stack = vec![0u8; 0x1c0];
        let mut a = vec![0u8; 0x140];
        let mut slot = vec![0u8; 0x88];
        let mut this = vec![0u8; 0x10];
        let mut context = flush_context(&mut stack, &mut a, &mut slot, &mut this, base);
        let a_at = a.as_ptr() as u64;
        let slot_at = slot.as_ptr() as u64;
        assert_eq!(flush_shape(&context, base), Some((a_at, FLUSH_BAD, slot_at)));

        // Wrong rax (must equal the copied handle at [r14+0x90]).
        let saved = context.Rax;
        context.Rax = saved + 8;
        assert_eq!(flush_shape(&context, base), None);
        context.Rax = saved;

        // Wrong/unaligned r14.
        context.R14 = a_at + 1;
        assert_eq!(flush_shape(&context, base), None);
        context.R14 = a_at + 8;
        assert_eq!(flush_shape(&context, base), None);
        context.R14 = a_at;

        // Wrong/unaligned rbx.
        context.Rbx = slot_at + 1;
        assert_eq!(flush_shape(&context, base), None);
        context.Rbx = slot_at + 8;
        assert_eq!(flush_shape(&context, base), None);
        context.Rbx = slot_at;

        // rdi must be rsi+8 and rsi readable.
        context.Rdi = context.Rsi;
        assert_eq!(flush_shape(&context, base), None);
        context.Rdi = context.Rsi + 8;
        context.Rsi = 0;
        assert_eq!(flush_shape(&context, base), None);
        context.Rsi = a_at; // any readable address is fine for the gate
        context.Rdi = context.Rsi + 8;
        assert_eq!(flush_shape(&context, base), Some((a_at, FLUSH_BAD, slot_at)));

        // The first handle must still match the slot's mirror.
        put_q(&mut a, 0x88, FLUSH_FIRST ^ 0x10);
        assert_eq!(flush_shape(&context, base), None);
        put_q(&mut a, 0x88, FLUSH_FIRST);

        // Each of the three caller return addresses is required.
        for at in [0x98usize, 0x148, 0x198] {
            let saved = {
                let mut b = [0u8; 8];
                b.copy_from_slice(&stack[at..at + 8]);
                u64::from_le_bytes(b)
            };
            put_q(&mut stack, at, saved + 1);
            assert_eq!(flush_shape(&context, base), None, "stack slot {at:#x}");
            put_q(&mut stack, at, 0);
            assert_eq!(flush_shape(&context, base), None, "stack slot {at:#x} zero");
            put_q(&mut stack, at, saved);
        }
        assert_eq!(flush_shape(&context, base), Some((a_at, FLUSH_BAD, slot_at)));

        // A heap bad pointer is neither reserved-private nor has a readable twin.
        assert_eq!(repair_candidate(FLUSH_BAD, FLUSH_TWIN_SPAN), None);
        assert!(flush_fix(&context, base).is_none());
    }

    #[test]
    fn flush_fix_needs_the_slot_twin_mirror_and_applies_to_the_copy() {
        let base = 0x7FFA_7C9F_0000usize;
        let mut stack = vec![0u8; 0x1c0];
        let mut a = vec![0u8; 0x140];
        let mut slot = vec![0u8; 0x88];
        let mut this = vec![0u8; 0x10];
        let mut context = flush_context(&mut stack, &mut a, &mut slot, &mut this, base);
        let a_at = a.as_ptr() as u64;
        let slot_at = slot.as_ptr() as u64;
        let twin = FLUSH_BAD ^ BIT35;
        let candidate = |_: u64, span: usize| {
            assert_eq!(span, FLUSH_TWIN_SPAN);
            Some(Repair { twin, bit35_was_clear: true })
        };
        let fix = flush_fix_with(&context, base, candidate).expect("mirror holds the twin");
        // The slot's own handle must equal the candidate's twin.
        put_q(&mut slot, 0x58, twin ^ 0x1000);
        assert!(flush_fix_with(&context, base, candidate).is_none());
        put_q(&mut slot, 0x58, twin);
        // No candidate (e.g. bad not in the reserved arena, twin not committed) rejects.
        assert!(flush_fix_with(&context, base, |_, _| None).is_none());
        // Applying the fix writes the twin into the scene object's copy and rax.
        fix.apply(&mut context);
        assert_eq!(context.Rax, twin);
        assert_eq!(read_qword(a_at + 0x90), Some(twin));
        assert_eq!(read_qword(a_at + 0x88), Some(FLUSH_FIRST));
        assert_eq!(read_qword(a_at + 0x98), Some(slot_at));
        assert_eq!(read_qword(slot_at + 0x58), Some(twin));
    }

    #[test]
    fn pool_shape_accepts_the_crash_frame_and_fix_clears_the_slot() {
        let base = 0x7FFA_7C9F_0000usize;
        let mut stack = vec![0u8; 0x100];
        let mut slot = vec![0u8; 0x40];
        let mut owner = vec![0u8; 0x60];
        let rsp = stack.as_mut_ptr() as u64;
        let slot_at = slot.as_mut_ptr() as u64;
        let owner_at = owner.as_mut_ptr() as u64;
        put_q(&mut stack, 0x00, (base + POOL_RET_LEAF) as u64);
        put_q(&mut stack, 0x28, slot_at);
        put_q(&mut stack, 0x30, (base + POOL_RET_DESTROY) as u64);
        put_q(&mut stack, 0x58, owner_at);
        put_q(&mut stack, 0x68, slot_at);
        put_q(&mut stack, 0x70, (base + POOL_RET_ARRAY) as u64);
        put_q(&mut stack, 0xa0, (base + POOL_RET_HANDLER) as u64);
        put_q(&mut slot, 0x00, BIT35);
        put_q(&mut slot, 0x08, 0);
        put_q(&mut owner, 0x40, slot_at - 0x18);
        put_d(&mut owner, 0x50, 1);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rsp = rsp;
        context.Rcx = BIT35;
        context.Rsi = BIT35;
        context.Rbx = owner_at;
        assert_eq!(pool_shape(&context, base), Some((slot_at, 0, owner_at)));
        let fix = pool_fix(&context, base).expect("the crash frame matches");
        let mut after = context;
        fix.apply(&mut after);
        assert_eq!(read_qword(slot_at), Some(0));
        assert_eq!(after.Rsi, slot_at);
        assert_eq!(after.Rax, 0);
        assert_eq!(after.Rcx, 0);
        assert_eq!(after.Rsp, rsp + 0x38);
        assert_eq!(after.Rip as usize, base + POOL_RET_DESTROY);
        // A wrong bad value, return address or owner byte rejects.
        let mut bad_rcx = context;
        bad_rcx.Rcx ^= 1;
        assert_eq!(pool_shape(&bad_rcx, base), None);
        let mut wrong_ret = context;
        put_q(&mut stack, 0x30, 0);
        assert_eq!(pool_shape(&wrong_ret, base), None);
        put_q(&mut stack, 0x30, (base + POOL_RET_DESTROY) as u64);
        put_d(&mut owner, 0x50, 2);
        assert_eq!(pool_shape(&wrong_ret, base), None);
    }

    #[test]
    fn release_shape_accepts_the_crash_frame_and_fix_restores_the_array() {
        let base = 0x7FFA_7C9F_0000usize;
        let mut stack = vec![0u8; 0x140];
        let mut node = vec![0u64; 8];
        let mut table = vec![0u64; 0x600];
        let rsp = stack.as_mut_ptr() as u64;
        let node_at = node.as_mut_ptr() as u64;
        let table_at = table.as_mut_ptr() as u64;
        let node_b: &mut [u8] = unsafe { std::slice::from_raw_parts_mut(node.as_mut_ptr() as *mut u8, 0x40) };
        let bad = 0x5_3bfdb900u64;
        let mut twin_buf = vec![0u64; 8];
        let twin = twin_buf.as_mut_ptr() as u64;
        assert_eq!(twin & 0xf, 0);
        let key = 0xe77fb665u32;
        put_q(&mut stack, 0x20, node_at);
        put_q(&mut stack, 0x28, (base + RELEASE_RET_CALLER) as u64);
        put_q(&mut stack, 0x78, (base + RELEASE_RET_DRAIN) as u64);
        put_q(&mut stack, 0xc8, (base + RELEASE_RET_CB) as u64);
        put_q(&mut stack, 0xf8, (base + RELEASE_RET_STEP) as u64);
        put_d(node_b, 0x00, key);
        put_d(node_b, 0x08, 4);
        put_d(node_b, 0x0c, 4);
        put_q(node_b, 0x10, bad);
        put_q(node_b, 0x18, 0);
        put_d(&mut stack, 0xac, key);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rsp = rsp;
        context.Rcx = bad;
        context.Rsi = bad;
        context.R8 = key as u64;
        context.Rdx = (key as u64 % 0x4b1) as u64;
        context.R9 = 0x4b1;
        context.R10 = table_at;
        context.Rdi = rsp + 0xac;
        assert_eq!(release_shape(&context, base), Some((node_at, bad, 4)));
        let fix = release_fix_with(&context, base, |b, span| {
            assert_eq!(b, bad);
            assert_eq!(span, 32);
            Some(Repair { twin, bit35_was_clear: true })
        })
        .expect("the crash frame matches");
        let mut after = context;
        fix.apply(&mut after);
        assert_eq!(read_qword(node_at + 0x10), Some(twin));
        assert_eq!(after.Rcx, twin);
        assert_eq!(after.Rsi, twin);
        // A wrong key, return address or table index rejects.
        let mut wrong_key = context;
        put_d(&mut stack, 0xac, key ^ 1);
        assert_eq!(release_shape(&wrong_key, base), None);
        put_d(&mut stack, 0xac, key);
        put_q(&mut stack, 0x78, 0);
        assert_eq!(release_shape(&wrong_key, base), None);
        put_q(&mut stack, 0x78, (base + RELEASE_RET_DRAIN) as u64);
        wrong_key.Rdx = 0;
        assert_eq!(release_shape(&wrong_key, base), None);
    }
}
