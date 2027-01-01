//! A pointer slot holding `2^49` (`0x200_0000_0000`, T-744), diagnosed (and
//! optionally skipped past) at `title+0x4da9f80`.
//!
//! A title job's per-thread context (`ctx`, `0x47ac0` bytes, vtable
//! `title+0x61e06a0`) keeps two pointer tables (`[ctx+0xdb40, ctx+0xe800)`
//! and `[ctx+0xe800, ctx+0x12180)`, 1840 slots in the second), each slot
//! either NULL or a pointer to a small slab object. Every object pointer has
//! a `0x58`-byte refcount descriptor in the table `T`
//! (`title+0x75df1c0`): `T + q * 0x58` where `q = (P - B) / S`, `B` is the
//! slab base (`title+0x75df1b8`, a `0x1b00000`-byte MEM_MAPPED region) and
//! `S` its stride (`title+0x75df1cc`, `0x20000`). The release routine
//! `title+0x4da9f50(ctx, P)` computes that descriptor and falls into
//! `title+0x4da9f80` (`mov eax, [rdx+0x20]; dec eax; mov [rdx+0x20], eax`),
//! which faults when the slot held `2^49` alone: `q` truncates to
//! `0xffffe3ed`, the descriptor lands outside every mapping, and the read of
//! its refcount at `+0x20` faults (`0x650413bc78` in the captured run).
//!
//! This module adds an independent vectored exception handler that
//! recognizes only an access violation read at `title+0x4da9f80` whose
//! registers, globals and slot agree:
//!
//! - `Info[0] == 0` (a read) and `Info[1] == Rdx + 0x20`;
//! - `Rip` and `ExceptionAddress` are `base+0x4da9f80`;
//! - `(Rdx - T) % 0x58 == 0`, `(Rax & 0xffffffff) == (Rdx - T) / 0x58` and
//!   `R8 == S` (with `S == 0x20000`, the shift the slot relation below
//!   embeds), all read at fault time from `B`, `T` and `S` (never written
//!   down at install: the title sets them when it starts, and `T` moves
//!   with its heap), and `B` a committed, readable MEM_MAPPED region of at
//!   least `0x1b00000` bytes;
//! - `Rcx` readable for `0x12180` bytes, with `[Rsp]` naming one of the two
//!   callers of the release: the cleanup loop's return `title+0x4da9f30`
//!   (`Rsi == Rcx`, `Rdi` an 8-byte-aligned offset in
//!   `[0xe800, 0x12180)`), or the setter's return `title+0x445b` or its
//!   copy's `title+0x311bb` (`Rbx == Rcx`, `Rdi` an index below 1840);
//! - the slot holds `P`, with `P != 0`, outside the slab
//!   (`P < B || P >= B + 0x1b00000`) and `((P - B) >> 17) & 0xffffffff ==
//!   (Rax & 0xffffffff)`.
//!
//! By default the handler is log-only: a matched fault logs one structured
//! `title ctx slot:` line (tid, rip, return, branch, ctx, index, slot, `P`,
//! `q`, descriptor, `B`/`S`/`T`, neighbor slots, the context's `+0x12198`
//! word and the hit count) and goes on to the crash report as it would
//! (`EXCEPTION_CONTINUE_SEARCH`), leaving the run unchanged. When
//! `LARP_CTX_SLOT_SKIP=1` asked for skipping, up to [`REPAIR_CAP`] matched
//! faults per process act as if the release had returned "not the last
//! reference": `rax = 0`, the return address is popped (`rip = [rsp]`,
//! `rsp += 8`) and the faulting instruction never runs; the cleanup path
//! then zeroes the bad slot and goes on, the setter path skips its refresh
//! branch and stores the new value. Nothing in memory is written by the
//! handler. Skipping needs the extra stack shape of the captured cleanup
//! path (`[rsp+0x80] == title+0x43c4606`, the job-end reset calling the
//! release); without it the fault is only logged and passed on.
//! `LARP_CTX_SLOT_GUARD=0` leaves the title's code and faults as they are.
//!
//! Alongside the handler, the same switch places a read-only entry probe on
//! the slot setter `title+0x4430` (and its copy `title+0x31190`, if its
//! prologue matches) through [`crate::callhook::hook_entry`]: when the value
//! being stored (`R8`) is not NULL and lies outside the slab (or is `2^49`),
//! it logs one `title ctx slot:` line naming the caller (`ret`) and the
//! arguments (`ctx`, `idx`, `new`, `mask`) at once, rate limited (first 16,
//! then powers of two), and passes through with every register, flag and
//! xmm0-5 restored. The thunk does not hand over the caller's stack pointer,
//! so the probe logs registers and the return address, not stack words. It
//! names the writer that stores `2^49`, which the handler alone cannot.
//! The handler acts only where the image's hash and the bytes at its four
//! code places match the tables byte for byte.

use std::ffi::{OsStr, c_void};
use std::fmt;
use std::mem::MaybeUninit;
use std::ptr::null_mut;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    PVECTORED_EXCEPTION_HANDLER,
};
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, MEM_MAPPED, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY,
    PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::callhook::{Regs, hook_entry};
use crate::table_clear_guard::{SiteMismatch, add, check_named_sites, read_qword, readable_range};

const SWITCH: &str = "LARP_CTX_SLOT_GUARD";
const SKIP_SWITCH: &str = "LARP_CTX_SLOT_SKIP";
/// The BLAKE3 of the only build the offsets below are for.
const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// Offset of the release's refcount decrement where the fault happens.
pub const SITE_RVA: usize = 0x4DA_9F80;
/// Offset of the release entry (`title+0x4da9f50(rcx=ctx, rdx=P)`).
pub const ENTRY_RVA: usize = 0x4DA_9F50;
/// Offset of the cleanup loop's first instruction (`title+0x4da9f10`).
pub const CLEANUP_LOOP_RVA: usize = 0x4DA_9F10;
/// Offset of the cleanup loop's first instruction past the release call:
/// where a skipped cleanup fault returns to zero its slot.
pub const CLEANUP_RETURN_RVA: usize = 0x4DA_9F30;
/// Return address inside the setter after its own release call.
pub const SETTER_RETURN_RVA: usize = 0x445B;
/// Return address inside the setter's copy after its release call.
pub const SETTER_COPY_RETURN_RVA: usize = 0x311BB;
/// Return address at `[rsp+0x80]` of the job-end reset (`title+0x43c4370`)
/// that calls the cleanup path.
pub const JOB_END_RETURN_RVA: usize = 0x43C_4606;
/// The stub slot setter (`title+0x4430`) and its copy (`title+0x31190`).
pub const SETTER_RVA: usize = 0x4430;
pub const SETTER_COPY_RVA: usize = 0x31190;
/// Title globals set at startup: slab base, descriptor table, stride.
pub const GLOBAL_B_RVA: usize = 0x75DF_1B8;
pub const GLOBAL_T_RVA: usize = 0x75DF_1C0;
pub const GLOBAL_S_RVA: usize = 0x75DF_1CC;

/// The bytes at `title+0x4da9f80`: `mov eax, [rdx+0x20]; dec eax; mov
/// [rdx+0x20], eax; je +6; test eax, eax; sete al`.
const SITE_BYTES: [u8; 15] = [
    0x8b, 0x42, 0x20, 0xff, 0xc8, 0x89, 0x42, 0x20, 0x74, 0x06, 0x85, 0xc0, 0x0f, 0x94, 0xc0,
];
/// The bytes right behind the site (`title+0x4da9f8f`): the `ret` and the
/// slot's `[rdx+0x40] = 0` free-list branch.
const FOLLOW_BYTES: [u8; 38] = [
    0xc3, 0x48, 0xc7, 0x42, 0x40, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x81, 0x00, 0x22, 0x01, 0x00, 0x49, 0x89, 0x10, 0x48,
    0x83, 0xc2, 0x38, 0x48, 0x89, 0x91, 0x00, 0x22, 0x01, 0x00, 0xff, 0x81, 0x08, 0x22, 0x01, 0x00, 0xeb, 0xd5,
];
/// The release entry `title+0x4da9f50`: `mov rax, rdx; sub rax, [B]; mov
/// r8d, [S]; xor edx, edx; div r8; mov eax, eax; imul rdx, rax, 0x58; add
/// rdx, [T]; jmp +8` (into the site).
const ENTRY_BYTES: [u8; 40] = [
    0x48, 0x89, 0xd0, 0x48, 0x2b, 0x05, 0x5e, 0x52, 0x83, 0x02, 0x44, 0x8b, 0x05, 0x6b, 0x52, 0x83, 0x02, 0x31, 0xd2, 0x49,
    0xf7, 0xf0, 0x89, 0xc0, 0x48, 0x6b, 0xd0, 0x58, 0x48, 0x03, 0x15, 0x4d, 0x52, 0x83, 0x02, 0xe9, 0x08, 0x00, 0x00, 0x00,
];
/// The cleanup loop `title+0x4da9f10`: `mov rdx, [rsi+rdi]; test rdx, rdx;
/// jne +0xf; add rdi, 8; cmp rdi, 0x12180; jne -0x16; jmp +0x12; mov rcx,
/// rsi; call +0x20; mov qword [rsi+rdi], 0; jmp -0x21`.
const CLEANUP_BYTES: [u8; 42] = [
    0x48, 0x8b, 0x14, 0x3e, 0x48, 0x85, 0xd2, 0x75, 0x0f, 0x48, 0x83, 0xc7, 0x08, 0x48, 0x81, 0xff, 0x80, 0x21, 0x01, 0x00, 0x75,
    0xea, 0xeb, 0x12, 0x48, 0x89, 0xf1, 0xe8, 0x20, 0x00, 0x00, 0x00, 0x48, 0xc7, 0x04, 0x3e, 0x00, 0x00, 0x00, 0x00, 0xeb, 0xdf,
];
/// The first ten bytes of the setter at `title+0x4430` (`push r14; push rsi;
/// push rdi; push rbp; push rbx; sub rsp, 0x20`), whole position-independent
/// instructions for the entry probe.
const SETTER_PROLOGUE: [u8; 10] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x20];

/// The offset right behind [`SITE_BYTES`], where [`FOLLOW_BYTES`] begins.
const FOLLOW_RVA: usize = SITE_RVA + SITE_BYTES.len();
/// The last image offset the checks read (`S` plus its four bytes).
const IMAGE_MIN: usize = GLOBAL_S_RVA + 4;

/// The slab: `B` to `B + 0x1b00000`, blocks of `S = 0x20000` bytes.
const SLAB_SIZE: u64 = 0x1b00000;
const SLAB_STRIDE: u64 = 0x20000;
/// `SLAB_STRIDE` is `1 << 17`; the slot relation shifts by this.
const SLAB_SHIFT: u32 = 17;
/// A descriptor's size, refcount offset and the smallest address it can sit at.
const DESC_STRIDE: u64 = 0x58;
const DESC_COUNT_AT: usize = 0x20;
const DESC_MIN: u64 = 8;
/// The context's pointer table `[ctx+0xe800, ctx+0x12180)` and the span of
/// `ctx` the handler requires readable; its `+0x12198` word is read on its own.
const SLOT_TABLE_START: u64 = 0xe800;
const SLOT_TABLE_END: u64 = 0x12180;
const SLOT_COUNT: u64 = (SLOT_TABLE_END - SLOT_TABLE_START) / 8;
const CTX_SPAN: usize = 0x12180;
const CTX_FLAGS_AT: usize = 0x12198;
/// `[rsp+0x80]` of the cleanup path: the job-end reset's return address.
const JOB_END_AT: usize = 0x80;
/// Addresses below this are never a mapped title pointer (the first 64 KiB
/// stay unallocated on Windows).
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// The corrupt value twice observed (`T-744`, 2026-12-09 and 2027-01-01).
const POW2_49: u64 = 1 << 49;
/// Most skips one process makes when skipping was asked for.
pub const REPAIR_CAP: u32 = 4;
/// Setter writes outside the slab logged at once; later ones at powers of two.
const PROBE_LOGGED: u32 = 16;

/// The guard the handler acts for: set before the handler is registered (so
/// the handler never sees half an install), and taken back when the
/// registration fails, so that a later install can try again. Null: none.
static GUARD: AtomicPtr<Guard> = AtomicPtr::new(null_mut());
/// Matched faults logged since process start.
static HITS: AtomicU32 = AtomicU32::new(0);
/// Skips made since process start, capped at [`REPAIR_CAP`].
static SKIPPED: AtomicU32 = AtomicU32::new(0);
/// Whether the cap-reached line has been logged.
static CAP_SAID: AtomicBool = AtomicBool::new(false);
/// Setter calls whose new value lay outside the slab.
static PROBE_HITS: AtomicU32 = AtomicU32::new(0);
/// Serializes install: the guard is published before registration, taken
/// back when registration fails, and the exception path stays lock-free.
static INSTALL_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Guard {
    base: usize,
    site: usize,
    skip: bool,
}

/// The image's slab globals as the title set them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Globals {
    b: u64,
    t: u64,
    s: u32,
}

/// Reads the three globals from the mapped image.
///
/// # Safety
/// `base` is the base of the mapped title image of at least [`IMAGE_MIN`]
/// bytes, which stays mapped while the guard is installed.
unsafe fn read_globals(base: usize) -> Globals {
    // SAFETY: as the function contract; the title writes these words at
    // startup, so they are read volatile.
    unsafe {
        Globals {
            b: ((base + GLOBAL_B_RVA) as *const u64).read_volatile(),
            t: ((base + GLOBAL_T_RVA) as *const u64).read_volatile(),
            s: ((base + GLOBAL_S_RVA) as *const u32).read_volatile(),
        }
    }
}

/// Whether `b` is the slab: a committed, readable `MEM_MAPPED` region
/// covering `[b, b + 0x1b00000)`.
fn slab_ok(b: u64) -> bool {
    if b < MIN_VALID_ADDRESS {
        return false;
    }
    let mut mbi = MaybeUninit::<MEMORY_BASIC_INFORMATION>::uninit();
    // SAFETY: `mbi` is valid writable storage for the query, and
    // `VirtualQuery` only reads the page tables.
    let got = unsafe {
        VirtualQuery(
            b as *const c_void,
            mbi.as_mut_ptr(),
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if got != std::mem::size_of::<MEMORY_BASIC_INFORMATION>() {
        return false;
    }
    // SAFETY: `VirtualQuery` filled the whole structure, checked above.
    let mbi = unsafe { mbi.assume_init() };
    if mbi.State != MEM_COMMIT || mbi.Type != MEM_MAPPED {
        return false;
    }
    if mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS) != 0 {
        return false;
    }
    let protect = mbi.Protect & 0xFF;
    let readable = matches!(
        protect,
        PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY
    );
    if !readable {
        return false;
    }
    let (Some(region_end), Some(need_end)) = (
        (mbi.BaseAddress as u64).checked_add(mbi.RegionSize as u64),
        b.checked_add(SLAB_SIZE),
    ) else {
        return false;
    };
    (mbi.BaseAddress as u64) <= b && region_end >= need_end
}

/// Which title path reached the release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Branch {
    /// The job-end cleanup loop, releasing every slot of `ctx`.
    Cleanup,
    /// The slot setter, releasing the old value it replaces.
    Setter,
}

impl Branch {
    fn name(self) -> &'static str {
        match self {
            Self::Cleanup => "cleanup",
            Self::Setter => "setter",
        }
    }
}

/// The branch whose release call returns to `ret_rva`, if any.
fn branch_of(ret_rva: usize) -> Option<Branch> {
    if ret_rva == CLEANUP_RETURN_RVA {
        Some(Branch::Cleanup)
    } else if ret_rva == SETTER_RETURN_RVA || ret_rva == SETTER_COPY_RETURN_RVA {
        Some(Branch::Setter)
    } else {
        None
    }
}

/// `q = (rdx - t) / 0x58`, the descriptor index the release computed, when
/// `rdx` is at least 8 and lies a whole number of descriptors past `t`.
fn desc_index(rdx: u64, t: u64) -> Option<u64> {
    if rdx < DESC_MIN {
        return None;
    }
    let delta = rdx.checked_sub(t)?;
    if delta % DESC_STRIDE != 0 {
        return None;
    }
    Some(delta / DESC_STRIDE)
}

/// Whether `p` is the out-of-slab pointer `q` names: `((p - b) >> 17) &
/// 0xffffffff == q` (the slot arithmetic the title's division truncated) and
/// `p` outside the slab `[b, b + 0x1b00000)`.
fn bad_pointer(p: u64, b: u64, q: u64) -> bool {
    if p == 0 {
        return false;
    }
    let Some(end) = b.checked_add(SLAB_SIZE) else {
        return false;
    };
    if p >= b && p < end {
        return false;
    }
    ((p.wrapping_sub(b) >> SLAB_SHIFT) & 0xffff_ffff) == q
}

/// Index and absolute address of the slot `rdi` names on `branch` for a
/// context at `ctx`: the cleanup passes a byte offset into the table
/// `[ctx+0xe800, ctx+0x12180)`, the setter an index into the same table.
fn slot_of(branch: Branch, ctx: u64, rdi: u64) -> Option<(u64, u64)> {
    match branch {
        Branch::Cleanup => {
            if rdi < SLOT_TABLE_START || rdi >= SLOT_TABLE_END || rdi & 7 != 0 {
                return None;
            }
            Some(((rdi - SLOT_TABLE_START) / 8, ctx.checked_add(rdi)?))
        }
        Branch::Setter => {
            if rdi >= SLOT_COUNT {
                return None;
            }
            let off = SLOT_TABLE_START.checked_add(rdi.checked_mul(8)?)?;
            Some((rdi, ctx.checked_add(off)?))
        }
    }
}

/// The fault as the handler sees it, in image-relative terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fault {
    code: NTSTATUS,
    parameters: u32,
    read_kind: u64,
    read_address: u64,
    rip_rva: usize,
    address_rva: usize,
    rdx: u64,
    rax: u64,
    r8: u64,
    rcx: u64,
    rbx: u64,
    rsi: u64,
    rdi: u64,
    /// The return address at `[rsp]`, relative to the image base.
    ret_rva: usize,
}

/// What [`locate`] found: the branch, the slot and the descriptor index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Located {
    branch: Branch,
    idx: u64,
    slot: u64,
    q: u64,
}

/// Recognizes the crash shape from the registers, the stack's return address
/// and the runtime globals, without touching memory: an access violation
/// reading `rdx+0x20` at the release site from one of the two callers, with
/// the descriptor arithmetic exact and the slot address inside the context.
fn locate(f: &Fault, g: &Globals) -> Option<Located> {
    if f.code != EXCEPTION_ACCESS_VIOLATION || f.parameters < 2 {
        return None;
    }
    if f.read_kind != 0 {
        return None;
    }
    if f.rip_rva != SITE_RVA || f.address_rva != SITE_RVA {
        return None;
    }
    let branch = branch_of(f.ret_rva)?;
    if f.rdx < DESC_MIN {
        return None;
    }
    if f.read_address != f.rdx.checked_add(DESC_COUNT_AT as u64)? {
        return None;
    }
    if g.t < MIN_VALID_ADDRESS || u64::from(g.s) != SLAB_STRIDE {
        return None;
    }
    let q = desc_index(f.rdx, g.t)?;
    if (f.rax & 0xffff_ffff) != q {
        return None;
    }
    if f.r8 != u64::from(g.s) {
        return None;
    }
    match branch {
        Branch::Cleanup => {
            if f.rsi != f.rcx {
                return None;
            }
        }
        Branch::Setter => {
            if f.rbx != f.rcx {
                return None;
            }
        }
    }
    let (idx, slot) = slot_of(branch, f.rcx, f.rdi)?;
    Some(Located { branch, idx, slot, q })
}

/// One matched fault, snapshotted safely for the log and the skip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Matched {
    tid: u32,
    rip_rva: usize,
    ret_rva: usize,
    ret: u64,
    branch: Branch,
    ctx: u64,
    idx: u64,
    slot: u64,
    p: u64,
    q: u64,
    desc: u64,
    globals: Globals,
    prev: Option<u64>,
    next: Option<u64>,
    ctx_flags: Option<u64>,
    /// Whether `[rsp+0x80]` is the job-end reset's return.
    job_end: bool,
}

/// What the handler does with one exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Not ours: pass it on with no diagnostic.
    Pass,
    /// Ours, diagnostic only: log and pass it on.
    Report,
    /// Ours, skipping asked for and within the cap: return from the release.
    Skip,
    /// Ours, skipping asked for, but the extra cleanup stack shape is absent:
    /// log and pass it on.
    ShapeMismatch,
    /// Ours, but the process used its skips: log once and pass it on.
    CapReached,
}

fn step(matched: bool, skip: bool, skipped: u32, job_end: bool) -> Step {
    if !matched {
        return Step::Pass;
    }
    if !skip {
        return Step::Report;
    }
    if skipped >= REPAIR_CAP {
        return Step::CapReached;
    }
    if !job_end {
        return Step::ShapeMismatch;
    }
    Step::Skip
}

/// Makes the release return "not the last reference": `eax = 0`, the return
/// address popped off the stack into `rip` and `rsp` advanced past it.
fn apply_skip(context: &mut CONTEXT, matched: &Matched) {
    context.Rax = 0;
    context.Rip = matched.ret;
    context.Rsp = context.Rsp.wrapping_add(8);
}

/// `None` as "unreadable", `Some` as hex.
struct DescribeHex(Option<u64>);

impl fmt::Display for DescribeHex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(value) => write!(f, "{value:#x}"),
            None => f.write_str("unreadable"),
        }
    }
}

/// An image offset as `title+0x...`.
struct DescribeRva(usize);

impl fmt::Display for DescribeRva {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "title+{:#x}", self.0)
    }
}

/// One matched frame as the handler's log lines print it. `fmt::Display`
/// formats into the deferred log's stack buffer, so the handler allocates
/// nothing.
struct Describe<'a>(&'a Matched);

impl fmt::Display for Describe<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let m = self.0;
        write!(
            f,
            "tid={:#x} rip={} ret={} branch={} ctx={:#x} idx={:#x} slot={:#x} P={:#x} q={:#x} desc={:#x} B={:#x} S={:#x} \
             T={:#x} prev={} next={} ctx_flags={} twin=NULL",
            m.tid,
            DescribeRva(m.rip_rva),
            DescribeRva(m.ret_rva),
            m.branch.name(),
            m.ctx,
            m.idx,
            m.slot,
            m.p,
            m.q,
            m.desc,
            m.globals.b,
            m.globals.s,
            m.globals.t,
            DescribeHex(m.prev),
            DescribeHex(m.next),
            DescribeHex(m.ctx_flags),
        )
    }
}

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its site.
    unsafe { handle(info) }
}

/// The handler's work: recognize the fault, snapshot the slot, and (when
/// asked, under the cap and with the cleanup stack shape) return from the
/// release without running it.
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
    let guard_ptr = GUARD.load(Ordering::Acquire);
    if guard_ptr.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: a guard stored in GUARD is never freed while a handler is
    // registered (`install_with` frees one only when the registration failed).
    let guard = unsafe { &*guard_ptr };
    let rip = context.Rip as usize;
    // Cheap rejection before any probe: unrelated faults never call `VirtualQuery`.
    if rip != guard.site {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if record.ExceptionAddress as usize != guard.site {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let faulted = record.ExceptionInformation[1] as u64;
    let rdx = context.Rdx;
    if faulted != rdx.wrapping_add(DESC_COUNT_AT as u64) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: the guard is installed only for the mapped image of at least
    // IMAGE_MIN bytes, which stays mapped.
    let globals = unsafe { read_globals(guard.base) };
    if !slab_ok(globals.b) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let rsp = context.Rsp;
    let Some(ret) = read_qword(rsp) else {
        return EXCEPTION_CONTINUE_SEARCH;
    };
    // The extra stack shape skipping needs: `[rsp+0x80]` is the job-end
    // reset's return. Unreadable counts as absent; logging does not need it.
    let job_end = add(rsp, JOB_END_AT).and_then(read_qword) == Some((guard.base + JOB_END_RETURN_RVA) as u64);
    let fault = Fault {
        code: record.ExceptionCode,
        parameters: record.NumberParameters,
        read_kind: record.ExceptionInformation[0] as u64,
        read_address: faulted,
        rip_rva: SITE_RVA,
        address_rva: SITE_RVA,
        rdx,
        rax: context.Rax,
        r8: context.R8,
        rcx: context.Rcx,
        rbx: context.Rbx,
        rsi: context.Rsi,
        rdi: context.Rdi,
        ret_rva: rva_of(ret as usize, guard.base),
    };
    let Some(located) = locate(&fault, &globals) else {
        return EXCEPTION_CONTINUE_SEARCH;
    };
    if !readable_range(fault.rcx, CTX_SPAN) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let Some(p) = read_qword(located.slot) else {
        return EXCEPTION_CONTINUE_SEARCH;
    };
    if !bad_pointer(p, globals.b, located.q) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // SAFETY: `GetCurrentThreadId` takes no arguments and returns this
    // thread's id.
    let tid = unsafe { GetCurrentThreadId() };
    let matched = Matched {
        tid,
        rip_rva: SITE_RVA,
        ret_rva: fault.ret_rva,
        ret,
        branch: located.branch,
        ctx: fault.rcx,
        idx: located.idx,
        slot: located.slot,
        p,
        q: located.q,
        desc: fault.rdx,
        globals,
        prev: located.slot.checked_sub(8).and_then(read_qword),
        next: add(located.slot, 8).and_then(read_qword),
        ctx_flags: add(fault.rcx, CTX_FLAGS_AT).and_then(read_qword),
        job_end,
    };
    loop {
        let skipped = SKIPPED.load(Ordering::Relaxed);
        match step(true, guard.skip, skipped, matched.job_end) {
            Step::Pass => return EXCEPTION_CONTINUE_SEARCH,
            Step::Report => {
                let hit = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                larp_core::deferred_log::log(format_args!(
                    "title ctx slot: slot pointer outside the slab at {}, hit {} not skipped (skip off), fault goes on: {}",
                    DescribeRva(SITE_RVA),
                    hit,
                    Describe(&matched)
                ));
                return EXCEPTION_CONTINUE_SEARCH;
            }
            Step::Skip => {
                if SKIPPED
                    .compare_exchange_weak(skipped, skipped.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    let hit = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                    apply_skip(context, &matched);
                    larp_core::deferred_log::log(format_args!(
                        "title ctx slot: skipped slot pointer {} of {} at {}, hit {}, release returns 0 to {}: {}",
                        skipped.saturating_add(1),
                        REPAIR_CAP,
                        DescribeRva(SITE_RVA),
                        hit,
                        DescribeRva(matched.ret_rva),
                        Describe(&matched)
                    ));
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
            Step::ShapeMismatch => {
                let hit = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                larp_core::deferred_log::log(format_args!(
                    "title ctx slot: skip asked at {} but the cleanup stack shape ([rsp+0x80] == {}) is not there, hit {}, fault goes on: {}",
                    DescribeRva(SITE_RVA),
                    DescribeRva(JOB_END_RETURN_RVA),
                    hit,
                    Describe(&matched)
                ));
                return EXCEPTION_CONTINUE_SEARCH;
            }
            Step::CapReached => {
                let hit = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                if !CAP_SAID.swap(true, Ordering::Relaxed) {
                    larp_core::deferred_log::log(format_args!(
                        "title ctx slot: skip cap of {} reached at {}, hit {}, fault goes on: {}",
                        REPAIR_CAP,
                        DescribeRva(SITE_RVA),
                        hit,
                        Describe(&matched)
                    ));
                }
                return EXCEPTION_CONTINUE_SEARCH;
            }
        }
    }
}

/// Rva of `address` in the image at `base`, or `usize::MAX` when it lies
/// below the base.
fn rva_of(address: usize, base: usize) -> usize {
    address.checked_sub(base).unwrap_or(usize::MAX)
}

/// Whether `new` is a value the slot must not hold: not NULL and either the
/// corrupt `2^49` alone or outside the slab `[b, b + 0x1b00000)`. `b` below
/// the first page means the title has not set its globals yet: nothing but
/// `2^49` is reported.
fn outside_slab(new: u64, b: u64) -> bool {
    if new == 0 {
        return false;
    }
    if new == POW2_49 {
        return true;
    }
    if b < MIN_VALID_ADDRESS {
        return false;
    }
    let Some(end) = b.checked_add(SLAB_SIZE) else {
        return false;
    };
    new < b || new >= end
}

/// Entry probe on the slot setter: logs a value outside the slab (the `2^49`
/// write included) with the caller's return address and the arguments, then
/// returns; the thunk restores every register before the setter runs.
unsafe extern "C" fn setter_entered(regs: *mut Regs) {
    // SAFETY: the thunk passes a valid pointer to the saved registers.
    let Some(r) = (unsafe { regs.as_ref() }) else {
        return;
    };
    let new = r.r8;
    if new == 0 {
        return;
    }
    let guard_ptr = GUARD.load(Ordering::Acquire);
    if guard_ptr.is_null() {
        return;
    }
    // SAFETY: an installed guard's base is the mapped title image of at
    // least IMAGE_MIN bytes, which stays mapped.
    let guard = unsafe { &*guard_ptr };
    // SAFETY: as above; the globals are read volatile at call time.
    let globals = unsafe { read_globals(guard.base) };
    if !outside_slab(new, globals.b) {
        return;
    }
    if !slab_ok(globals.b) {
        return;
    }
    let hit = PROBE_HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
    if hit <= PROBE_LOGGED || hit.is_power_of_two() {
        // SAFETY: `GetCurrentThreadId` takes no arguments.
        let tid = unsafe { GetCurrentThreadId() };
        larp_core::deferred_log::log(format_args!(
            "title ctx slot: setter stores a value outside the slab at {}, hit {}: tid={:#x} ret={} idx={:#x} new={:#x} mask={:#x} \
             ctx={:#x} rax={:#x} r10={:#x} r11={:#x} B={:#x} S={:#x} T={:#x}",
            DescribeRva(SETTER_RVA),
            hit,
            tid,
            DescribeRva(rva_of(r.ret as usize, guard.base)),
            r.rdx,
            new,
            r.r9 & 0xffff_ffff,
            r.rcx,
            r.rax,
            r.r10,
            r.r11,
            globals.b,
            globals.s,
            globals.t,
        ));
    }
}

/// Whether the skip switch asked for skipping: only the exact word `1`.
fn skip_asked(value: Option<&OsStr>) -> bool {
    value == Some(OsStr::new("1"))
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
    /// The system did not register the handler: no guard is in place, and a
    /// later install may try again.
    RegistrationFailed,
}

/// The four code checks, by name and offset in the image.
const CHECKS: [(&str, usize, &[u8]); 4] = [
    ("entry", ENTRY_RVA, &ENTRY_BYTES),
    ("cleanup", CLEANUP_LOOP_RVA, &CLEANUP_BYTES),
    ("site", SITE_RVA, &SITE_BYTES),
    ("follow", FOLLOW_RVA, &FOLLOW_BYTES),
];

/// The last offset the checks reach, also covering the runtime globals
/// against the image size.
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
    if image_size < IMAGE_MIN {
        return Err(SiteMismatch::OutOfBounds {
            site: "globals",
            offset: GLOBAL_B_RVA,
            need: IMAGE_MIN - GLOBAL_B_RVA,
            have: image_size,
        });
    }
    Ok(end.max(IMAGE_MIN))
}

fn check_bytes(image: &[u8]) -> Result<(), SiteMismatch> {
    check_named_sites(image, &CHECKS)
}

/// Checks the mapped image at `base` for the four code places and the globals.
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

/// Places the entry probe on the slot setter (and its copy when the prologue
/// matches there too). Failures are logged and change nothing.
///
/// # Safety
/// The image is mapped at `base`, stays so, and no title thread runs yet.
unsafe fn install_probe(base: usize) {
    for (name, rva) in [("setter", SETTER_RVA), ("setter copy", SETTER_COPY_RVA)] {
        // SAFETY: the image is mapped at `base` (checked by the caller); the
        // prologue bytes are whole position-independent instructions and
        // `hook_entry` compares them with the image before writing anything.
        match unsafe { hook_entry(base + rva, &SETTER_PROLOGUE, setter_entered) } {
            Ok(()) => tracing::info!("hook: title ctx slot writer probe placed at title+{rva:#x} ({name})"),
            Err(why) => tracing::warn!("title ctx slot: writer probe at title+{rva:#x} ({name}) not placed: {why}"),
        }
    }
}

/// Places the ctx slot guard for the image at `base`, whose original BLAKE3 is
/// `hash`, unless `LARP_CTX_SLOT_GUARD=0`. Skipping is off unless
/// `LARP_CTX_SLOT_SKIP=1`. The writer probe on the slot setter is placed with
/// the guard.
///
/// # Safety
/// The image is mapped at `base`, stays so, and no title thread runs yet.
pub unsafe fn install(hash: &str, base: usize, image_size: usize) {
    const WITHOUT: &str = "a context slot holding 2^49 keeps ending the run at title+0x4da9f80";
    if larp_core::switch::asked(SWITCH) == Some(false) {
        tracing::info!("title ctx slot: the title's code and faults stay as they are ({SWITCH}=0); {WITHOUT}");
        return;
    }
    if hash != BUILD {
        tracing::debug!("title ctx slot: another build; {WITHOUT}");
        return;
    }
    match unsafe { check_mapped(base, image_size) } {
        Ok(()) => {}
        Err(why) => {
            tracing::warn!("title ctx slot: {why}; {WITHOUT}");
            return;
        }
    }
    let skip = skip_asked(std::env::var_os(SKIP_SWITCH).as_deref());
    let guard = Guard { base, site: base + SITE_RVA, skip };
    let result = install_with(guard, |handler| {
        // Ahead of the crash report's handler, which reports this fault as a
        // first-chance exception; every non-matching exception goes on to the search.
        // SAFETY: the handler reads validated memory and changes the context
        // only for its one site with a matched fault.
        unsafe { AddVectoredExceptionHandler(1, handler) }
    });
    match result {
        Install::Done => {
            tracing::info!(
                "hook: title ctx slot guard placed (title+{:#x}, {}, skip={skip})",
                SITE_RVA,
                if skip { "skip" } else { "log-only" }
            );
            // SAFETY: the image is mapped and no title thread runs yet.
            unsafe { install_probe(base) };
        }
        Install::AlreadyInstalled => tracing::debug!("title ctx slot: guard already in place"),
        Install::RegistrationFailed => {
            tracing::warn!("title ctx slot: the system did not register the exception handler; {WITHOUT}")
        }
        Install::ImageMismatch(why) => tracing::warn!("title ctx slot: {why}; {WITHOUT}"),
    }
}

fn install_with(
    guard: Guard,
    register: impl FnOnce(PVECTORED_EXCEPTION_HANDLER) -> *mut c_void,
) -> Install {
    let _guard = INSTALL_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let fresh = Box::into_raw(Box::new(guard));
    if GUARD.compare_exchange(null_mut(), fresh, Ordering::AcqRel, Ordering::Acquire).is_err() {
        // SAFETY: ours, never stored.
        drop(unsafe { Box::from_raw(fresh) });
        return Install::AlreadyInstalled;
    }
    if register(Some(on_fault)).is_null() {
        GUARD.store(null_mut(), Ordering::Release);
        // SAFETY: ours, and no longer stored.
        drop(unsafe { Box::from_raw(fresh) });
        return Install::RegistrationFailed;
    }
    Install::Done
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::EXCEPTION_BREAKPOINT;
    use windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD;

    const BASE: usize = 0x7FFA_5814_0000;
    /// The slab base and stride of the captured run, and the globals read
    /// from its image.
    const B: u64 = 0x3826_0000;
    const S: u32 = 0x20000;
    const T: u64 = 0xd041_d62e0;
    /// The descriptor index `q` the captured `2^49` pointer produced.
    const Q: u64 = 0xffff_e3ed;
    const CTX: u64 = 0xd077_c8040;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        let guard = TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        GUARD.store(null_mut(), Ordering::Release);
        HITS.store(0, Ordering::Relaxed);
        SKIPPED.store(0, Ordering::Relaxed);
        CAP_SAID.store(false, Ordering::Relaxed);
        PROBE_HITS.store(0, Ordering::Relaxed);
        guard
    }

    fn guard(skip: bool) -> Guard {
        Guard { base: BASE, site: BASE + SITE_RVA, skip }
    }

    fn globals() -> Globals {
        Globals { b: B, t: T, s: S }
    }

    /// The descriptor address and the faulting read of the captured run.
    fn desc() -> u64 {
        T.wrapping_add(Q.wrapping_mul(DESC_STRIDE))
    }

    #[test]
    fn the_code_checks_agree_with_the_report_and_reject_any_difference() {
        assert_eq!(CHECKS[0], ("entry", ENTRY_RVA, ENTRY_BYTES.as_slice()));
        assert_eq!(CHECKS[1], ("cleanup", CLEANUP_LOOP_RVA, CLEANUP_BYTES.as_slice()));
        assert_eq!(CHECKS[2], ("site", SITE_RVA, SITE_BYTES.as_slice()));
        assert_eq!(CHECKS[3], ("follow", FOLLOW_RVA, FOLLOW_BYTES.as_slice()));
        // The entry's `jmp +8` lands on the site, the site's 15 bytes end
        // where the follow block begins, and the cleanup loop's `call +0x20`
        // returns to CLEANUP_RETURN_RVA and targets the entry.
        assert_eq!(ENTRY_RVA + ENTRY_BYTES.len() + 8, SITE_RVA);
        assert_eq!(SITE_RVA + SITE_BYTES.len(), FOLLOW_RVA);
        assert_eq!(&CLEANUP_BYTES[27..32], &[0xe8, 0x20, 0x00, 0x00, 0x00]);
        assert_eq!(CLEANUP_LOOP_RVA + 27 + 5, CLEANUP_RETURN_RVA);
        assert_eq!(CLEANUP_RETURN_RVA + 0x20, ENTRY_RVA);
        // The entry's RIP-relative loads point at the three globals.
        assert_eq!(ENTRY_RVA + 3 + 7 + 0x0283_525e, GLOBAL_B_RVA);
        assert_eq!(ENTRY_RVA + 10 + 7 + 0x0283_526b, GLOBAL_S_RVA);
        assert_eq!(ENTRY_RVA + 28 + 7 + 0x0283_524d, GLOBAL_T_RVA);
        // The site instruction order: mov eax,[rdx+0x20]; dec eax; mov [rdx+0x20],eax.
        assert_eq!(&SITE_BYTES[0..3], &[0x8b, 0x42, 0x20]);
        assert_eq!(&SITE_BYTES[3..5], &[0xff, 0xc8]);
        assert_eq!(&SITE_BYTES[5..8], &[0x89, 0x42, 0x20]);
        // The setter prologue is the first ten bytes the report dumps.
        assert_eq!(SETTER_PROLOGUE, [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x20]);
        assert_eq!(SLOT_COUNT, 1840);

        let mut image = vec![0u8; 0x180];
        let sites: [(&str, usize, &[u8]); 4] = [
            ("entry", 0x00, ENTRY_BYTES.as_slice()),
            ("cleanup", 0x30, CLEANUP_BYTES.as_slice()),
            ("site", 0x60, SITE_BYTES.as_slice()),
            ("follow", 0x70, FOLLOW_BYTES.as_slice()),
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
            check_end(SITE_RVA + SITE_BYTES.len() - 1),
            Err(SiteMismatch::OutOfBounds {
                site: "site",
                offset: SITE_RVA,
                need: SITE_BYTES.len(),
                have: SITE_RVA + SITE_BYTES.len() - 1,
            })
        );
        // The globals must lie inside the image too.
        assert_eq!(
            check_end(IMAGE_MIN - 1),
            Err(SiteMismatch::OutOfBounds {
                site: "globals",
                offset: GLOBAL_B_RVA,
                need: IMAGE_MIN - GLOBAL_B_RVA,
                have: IMAGE_MIN - 1,
            })
        );
        assert_eq!(check_end(IMAGE_MIN), Ok(IMAGE_MIN));
        // A small image fails closed before any read.
        assert_eq!(
            unsafe { check_mapped(image.as_ptr() as usize, image.len()) },
            Err(SiteMismatch::OutOfBounds {
                site: "entry",
                offset: ENTRY_RVA,
                need: ENTRY_BYTES.len(),
                have: image.len(),
            })
        );
        assert!(check_end(0).is_err());
    }

    #[test]
    fn desc_index_accepts_only_whole_descriptor_steps_from_the_table() {
        assert_eq!(desc_index(desc(), T), Some(Q));
        assert_eq!(desc(), 0x6504_13bc58);
        assert_eq!(desc().wrapping_add(DESC_COUNT_AT as u64), 0x6504_13bc78);
        assert_eq!(desc_index(T, T), Some(0));
        assert_eq!(desc_index(T + DESC_STRIDE, T), Some(1));
        // Below the table, below 8, or between descriptors: not this shape.
        assert_eq!(desc_index(T - DESC_STRIDE, T), None);
        assert_eq!(desc_index(7, 0), None);
        assert_eq!(desc_index(8, 0), None);
        assert_eq!(desc_index(desc() + 1, T), None);
        assert_eq!(desc_index(desc() + DESC_STRIDE - 1, T), None);
        assert_eq!(desc_index(desc(), T + 1), None);
        assert_eq!(desc_index(u64::MAX, T), None);
    }

    #[test]
    fn bad_pointer_accepts_only_the_out_of_slab_pointer_q_names() {
        let p = B.wrapping_add(Q.wrapping_mul(SLAB_STRIDE));
        assert_eq!(p, POW2_49, "the captured slot held 2^49");
        assert_eq!(((p.wrapping_sub(B)) >> 17) & 0xffff_ffff, Q);
        assert!(!slab_contains(p, B));
        assert!(bad_pointer(p, B, Q));
        // The wrong q, a NULL, or a pointer inside the slab reject.
        assert!(!bad_pointer(p, B, Q + 1));
        assert!(!bad_pointer(0, B, Q));
        assert!(!bad_pointer(B, B, 0));
        assert!(!bad_pointer(B + 0x20000, B, 1));
        assert!(!bad_pointer(B + SLAB_SIZE - 8, B, 0xd8));
        // One past the slab is outside it again.
        assert!(bad_pointer(B + SLAB_SIZE, B, (SLAB_SIZE >> 17) & 0xffff_ffff));
        // Below the slab the subtraction wraps, as the title's did.
        assert!(bad_pointer(B.wrapping_sub(SLAB_STRIDE), B, 0xffff_ffff));
    }

    /// Whether `p` lies in the slab `[b, b + 0x1b00000)`.
    fn slab_contains(p: u64, b: u64) -> bool {
        p >= b && p < b + SLAB_SIZE
    }

    #[test]
    fn slot_of_locates_cleanup_offsets_and_setter_indices() {
        // The captured cleanup slot: rdi = 0xf880, index 0x210, ctx+0xf880.
        assert_eq!(slot_of(Branch::Cleanup, CTX, 0xf880), Some((0x210, 0xd077_d78c0)));
        assert_eq!(CTX + 0xf880, 0xd077_d78c0);
        assert_eq!(slot_of(Branch::Cleanup, CTX, 0xe800), Some((0, CTX + 0xe800)));
        assert_eq!(slot_of(Branch::Cleanup, CTX, 0x12178), Some((SLOT_COUNT - 1, CTX + 0x12178)));
        assert_eq!(slot_of(Branch::Cleanup, CTX, 0xe7f8), None);
        assert_eq!(slot_of(Branch::Cleanup, CTX, 0x12180), None);
        assert_eq!(slot_of(Branch::Cleanup, CTX, 0xe804), None);
        assert_eq!(slot_of(Branch::Cleanup, u64::MAX, 0xe800), None);
        // The 2026-12-09 setter fault: idx 0x28, slot ctx+0xe940.
        assert_eq!(slot_of(Branch::Setter, CTX, 0x28), Some((0x28, CTX + 0xe940)));
        assert_eq!(slot_of(Branch::Setter, CTX, 0), Some((0, CTX + 0xe800)));
        assert_eq!(slot_of(Branch::Setter, CTX, SLOT_COUNT - 1), Some((SLOT_COUNT - 1, CTX + 0x12178)));
        assert_eq!(slot_of(Branch::Setter, CTX, SLOT_COUNT), None);
        assert_eq!(slot_of(Branch::Setter, CTX, u64::MAX), None);
    }

    #[test]
    fn branch_of_names_only_the_three_return_sites() {
        assert_eq!(branch_of(CLEANUP_RETURN_RVA), Some(Branch::Cleanup));
        assert_eq!(branch_of(SETTER_RETURN_RVA), Some(Branch::Setter));
        assert_eq!(branch_of(SETTER_COPY_RETURN_RVA), Some(Branch::Setter));
        for rva in [0, SITE_RVA, CLEANUP_RETURN_RVA + 1, SETTER_RETURN_RVA - 1, SETTER_COPY_RETURN_RVA + 1] {
            assert_eq!(branch_of(rva), None, "{rva:#x}");
        }
    }

    /// The captured cleanup crash as a [`Fault`].
    fn cleanup_fault() -> Fault {
        Fault {
            code: EXCEPTION_ACCESS_VIOLATION,
            parameters: 2,
            read_kind: 0,
            read_address: desc() + DESC_COUNT_AT as u64,
            rip_rva: SITE_RVA,
            address_rva: SITE_RVA,
            rdx: desc(),
            rax: Q,
            r8: u64::from(S),
            rcx: CTX,
            rbx: 0,
            rsi: CTX,
            rdi: 0xf880,
            ret_rva: CLEANUP_RETURN_RVA,
        }
    }

    fn changed(change: impl FnOnce(&mut Fault)) -> Fault {
        let mut fault = cleanup_fault();
        change(&mut fault);
        fault
    }

    #[test]
    fn locate_accepts_only_the_exact_crash_shape() {
        let found = locate(&cleanup_fault(), &globals()).expect("the captured frame matches");
        assert_eq!(
            found,
            Located { branch: Branch::Cleanup, idx: 0x210, slot: 0xd077_d78c0, q: Q }
        );
        assert!(bad_pointer(POW2_49, B, found.q));

        // The setter branch (2026-12-09): rdi is the index and rbx == rcx.
        let mut setter = cleanup_fault();
        setter.ret_rva = SETTER_RETURN_RVA;
        setter.rdi = 0x28;
        setter.rbx = CTX;
        setter.rsi = 0;
        assert_eq!(
            locate(&setter, &globals()),
            Some(Located { branch: Branch::Setter, idx: 0x28, slot: CTX + 0xe940, q: Q })
        );
        let mut copy = setter;
        copy.ret_rva = SETTER_COPY_RETURN_RVA;
        assert!(locate(&copy, &globals()).is_some(), "the setter copy's return is the same fault");

        for (name, fault) in [
            ("code", changed(|f| f.code = EXCEPTION_BREAKPOINT)),
            ("parameters", changed(|f| f.parameters = 1)),
            ("read kind", changed(|f| f.read_kind = 1)),
            ("read address", changed(|f| f.read_address += 4)),
            ("read address below", changed(|f| f.read_address = desc())),
            ("rip", changed(|f| f.rip_rva = SITE_RVA + 1)),
            ("exception address", changed(|f| f.address_rva = SITE_RVA + 3)),
            ("return", changed(|f| f.ret_rva = CLEANUP_RETURN_RVA + 5)),
            ("return unreadable", changed(|f| f.ret_rva = usize::MAX)),
            ("rdx below 8", changed(|f| f.rdx = 7)),
            ("rdx below table", changed(|f| f.rdx = T - DESC_STRIDE)),
            ("rdx between descriptors", changed(|f| f.rdx += 1)),
            ("rax wrong", changed(|f| f.rax = Q + 1)),
            ("r8", changed(|f| f.r8 = u64::from(S) * 2)),
            ("rsi cleanup", changed(|f| f.rsi = CTX + 8)),
            ("rdi cleanup below", changed(|f| f.rdi = 0xe7f8)),
            ("rdi cleanup end", changed(|f| f.rdi = 0x12180)),
            ("rdi cleanup unaligned", changed(|f| f.rdi = 0xe804)),
        ] {
            assert_eq!(locate(&fault, &globals()), None, "{name}");
        }
        // The rax high half does not matter: only eax was computed.
        let mut high = cleanup_fault();
        high.rax = Q | (0xdead_0000 << 32);
        assert!(locate(&high, &globals()).is_some());

        // Setter gates: rbx == rcx, and rdi below the table's count.
        for (name, change) in [
            ("rbx", changed(|f| {
                f.ret_rva = SETTER_RETURN_RVA;
                f.rbx = CTX + 8;
                f.rdi = 0x28;
            })),
            ("setter idx past the table", changed(|f| {
                f.ret_rva = SETTER_RETURN_RVA;
                f.rbx = CTX;
                f.rdi = SLOT_COUNT;
            })),
        ] {
            assert_eq!(locate(&change, &globals()), None, "{name}");
        }

        // An unset table or a stride other than the shift are not this crash.
        assert_eq!(locate(&cleanup_fault(), &Globals { t: 0, ..globals() }), None);
        assert_eq!(locate(&cleanup_fault(), &Globals { s: 0x40000, ..globals() }), None);
        // `locate` does not look at the slab base: the handler checks `B`
        // with `slab_ok` before it is ever called.
        assert!(locate(&cleanup_fault(), &Globals { b: 0, ..globals() }).is_some());
    }

    #[test]
    fn step_reports_skips_below_the_cap_and_honours_the_stack_shape() {
        // Not ours.
        assert_eq!(step(false, false, 0, true), Step::Pass);
        assert_eq!(step(false, true, 0, true), Step::Pass);
        // Diagnostic mode never skips, whatever the count or the stack shape.
        assert_eq!(step(true, false, 0, true), Step::Report);
        assert_eq!(step(true, false, REPAIR_CAP, false), Step::Report);
        // Skip mode needs the cleanup stack shape (job-end return at [rsp+0x80]).
        assert_eq!(step(true, true, 0, false), Step::ShapeMismatch);
        assert_eq!(step(true, true, REPAIR_CAP - 1, false), Step::ShapeMismatch);
        // Below the cap with the shape: skip; at the cap: report.
        assert_eq!(step(true, true, 0, true), Step::Skip);
        assert_eq!(step(true, true, REPAIR_CAP - 1, true), Step::Skip);
        assert_eq!(step(true, true, REPAIR_CAP, true), Step::CapReached);
        assert_eq!(step(true, true, REPAIR_CAP + 1, true), Step::CapReached);
    }

    #[test]
    fn apply_skip_returns_zero_from_the_release_and_pops_the_return_address() {
        let matched = Matched {
            tid: 0x32fc,
            rip_rva: SITE_RVA,
            ret_rva: CLEANUP_RETURN_RVA,
            ret: (BASE as u64) + CLEANUP_RETURN_RVA as u64,
            branch: Branch::Cleanup,
            ctx: CTX,
            idx: 0x210,
            slot: 0xd077_d78c0,
            p: POW2_49,
            q: Q,
            desc: desc(),
            globals: globals(),
            prev: Some(0),
            next: Some(0),
            ctx_flags: Some(0),
            job_end: true,
        };
        let rsp = 0x0000_00FA_40EF_F908u64;
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rax = Q | 0x1234_0000_0000;
        context.Rsp = rsp;
        context.Rip = (BASE as u64) + SITE_RVA as u64;
        context.Rcx = CTX;
        apply_skip(&mut context, &matched);
        // The release reports "not the last reference" and returns to its
        // caller; the faulting instruction never runs.
        assert_eq!(context.Rax, 0);
        assert_eq!(context.Rip, (BASE as u64) + CLEANUP_RETURN_RVA as u64);
        assert_eq!(context.Rsp, rsp + 8);
        // Nothing else in the context is touched (the release is a leaf).
        assert_eq!(context.Rcx, CTX);
        assert_eq!(context.Rdx, 0);
    }

    #[test]
    fn skip_asked_only_opts_in_on_exactly_one() {
        assert!(skip_asked(Some(OsStr::new("1"))));
        for word in ["0", "", "true", "yes", "on", "11", " 1"] {
            assert!(!skip_asked(Some(OsStr::new(word))), "{word:?}");
        }
        assert!(!skip_asked(None));
    }

    #[test]
    fn outside_slab_flags_only_non_null_values_below_or_past_the_slab() {
        assert!(outside_slab(POW2_49, B));
        assert!(outside_slab(B - 8, B));
        assert!(outside_slab(B + SLAB_SIZE, B));
        assert!(outside_slab(0x1000, B));
        // A NULL new value is the healthy clear; a slab pointer is healthy.
        assert!(!outside_slab(0, B));
        assert!(!outside_slab(B, B));
        assert!(!outside_slab(B + 0x20000, B));
        assert!(!outside_slab(B + SLAB_SIZE - 8, B));
        // Before the title sets its globals only the known corrupt value counts.
        assert!(outside_slab(POW2_49, 0));
        assert!(!outside_slab(0x1000, 0));
        // A slab base whose end would wrap does not flag ordinary values.
        assert!(!outside_slab(0x1000, u64::MAX - 8));
    }

    #[test]
    fn installed_handler_catches_only_its_frame_and_passes_on_in_diagnostic_mode() {
        let _serial = serial();
        // A refused registration leaves no guard.
        assert_eq!(install_with(guard(false), |_| null_mut()), Install::RegistrationFailed);
        assert!(GUARD.load(Ordering::Acquire).is_null(), "a failed registration keeps no guard");

        let mut registered = None;
        assert_eq!(
            install_with(guard(false), |handler| {
                registered = handler;
                std::ptr::dangling_mut::<c_void>()
            }),
            Install::Done
        );
        assert_eq!(
            registered.map(|handler| handler as *const c_void),
            Some(on_fault as *const c_void),
            "the handler itself is what is registered"
        );
        let mut again = 0;
        assert_eq!(
            install_with(guard(false), |_handler| {
                again += 1;
                std::ptr::dangling_mut::<c_void>()
            }),
            Install::AlreadyInstalled
        );
        assert_eq!(again, 0, "an install already in place registers nothing");

        // A fault at another site or with a non-av code is not ours and is
        // left exactly as it came in.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rip = (BASE + SITE_RVA - 4) as u64;
        context.Rdx = desc();
        let mut record: EXCEPTION_RECORD = unsafe { std::mem::zeroed() };
        record.ExceptionCode = EXCEPTION_ACCESS_VIOLATION;
        record.ExceptionAddress = context.Rip as *mut c_void;
        record.NumberParameters = 2;
        record.ExceptionInformation[1] = (desc() + DESC_COUNT_AT as u64) as usize;
        let mut info = EXCEPTION_POINTERS { ExceptionRecord: &mut record, ContextRecord: &mut context };
        // SAFETY: the record and context live across the call.
        let action = unsafe { on_fault(&mut info) };
        assert_eq!(action, EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(HITS.load(Ordering::Relaxed), 0, "a fault at another site is not counted");
        assert_eq!(SKIPPED.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn racing_installs_register_exactly_one_handler() {
        let _serial = serial();
        let registered = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let done = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let threads: Vec<_> = (0..6)
            .map(|_| {
                let registered = registered.clone();
                let done = done.clone();
                std::thread::spawn(move || {
                    let got = install_with(guard(false), |handler| {
                        assert_eq!(handler.map(|h| h as *const c_void), Some(on_fault as *const c_void));
                        registered.fetch_add(1, Ordering::Relaxed);
                        std::ptr::dangling_mut::<c_void>()
                    });
                    if got == Install::Done {
                        done.fetch_add(1, Ordering::Relaxed);
                    }
                    got
                })
            })
            .collect();
        let results: Vec<Install> = threads
            .into_iter()
            .map(|thread| thread.join().expect("install threads do not panic"))
            .collect();
        assert_eq!(registered.load(Ordering::Relaxed), 1, "one handler registered");
        assert_eq!(done.load(Ordering::Relaxed), 1, "one install reports Done");
        assert_eq!(
            results.iter().filter(|got| **got == Install::AlreadyInstalled).count(),
            5,
            "the rest find the install already in place"
        );
        assert!(!GUARD.load(Ordering::Acquire).is_null(), "a guard is in place");
    }
}
