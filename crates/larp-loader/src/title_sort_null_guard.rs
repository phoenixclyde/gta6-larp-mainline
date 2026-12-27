//! The title's `type=2` sort on a corrupt record, diagnosed (and optionally
//! skipped past) on a null element array (crash `larp-image+0x1e7923`,
//! read `0x1c`, T-319).
//!
//! The title's fixed "command/job" table (`title+0x97dfe58` + slot ->
//! container `title+0x97e0680`, 132 records of `0x30` bytes at the
//! container's `+8` pointer) held record 0 as `id=3`, `type=2`, `tag="MB_R"`,
//! `hash=0x6e0cef10`, `tick=1000`, `sub=0`, `count(+0x24)=8` and
//! `ptr(+0x28)=0`. The record's type dispatcher (`+0x50a1150`) loads
//! `eax=[rcx+4]` (2), `edx=[rcx+0x24]` (8) and `rcx=[rcx+0x28]` (0), and
//! jumps to the sort routine `F0` at `title+0x1e78f0`, which walks `count`
//! elements of `0x20` bytes at `ptr`. Its first round reads
//! `test byte [rdi+0x1c], 4` at `+0x1e7923` with `rdi = ptr = 0`, faulting
//! on `[0x1c]`. (The empty state is `count == 0`, which `F0`'s entry skips
//! straight to `+0x1e7a1d`.)
//!
//! This module adds an independent vectored exception handler that
//! recognizes only an access violation reading `0x1c` at `title+0x1e7923`
//! whose registers and stack frame match that call exactly (`rdi=0`,
//! `rdx=count>0`, `rsi=rax=count<<5`, the return address at `[rsp+0x78]`
//! one of the two returns of `call +0x50a1150` in the caller loop, and the
//! record at `[rsp+0x50]` readable with `type=2`, `count=rdx` and `ptr=0`),
//! snapshots the record, and logs one structured line. By default the
//! fault then goes on to the crash report as it would
//! (`EXCEPTION_CONTINUE_SEARCH`). When `LARP_SORT_NULL_SKIP=1` asked for
//! skipping, up to [`SKIP_CAP`] matched faults per process mark the
//! record's count as 1 (so both `F0` and the follow-up `+0x50a1190` pass
//! skip it: the latter only merges when `count >= 2`) and resume at
//! `+0x1e7a1d` with `rsi`, `r12`, `r15` and `rax` zero, as if `count` were
//! 0. Skipping masks the symptom, writes title record state shared with
//! other threads and is capped so a widely damaged table still ends the
//! process. The handler acts only where the image's bytes at the faulting
//! site, the empty-count path and both caller loops match the table byte
//! for byte.

use std::ffi::c_void;
use std::fmt;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    PVECTORED_EXCEPTION_HANDLER,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::table_clear_guard::{SiteMismatch, add, check_named_sites, read_qword, readable_range, writable_range};

/// Offset in the image of the sort's element flag read
/// (`test byte [rdi+0x1c], 4`), where the crash faults.
pub const SITE_RVA: usize = 0x1E_7923;
/// Offset in the image of the sort's empty-count path (`count == 0`),
/// where a skipped record resumes.
pub const SKIP_TO_RVA: usize = 0x1E_7A1D;
/// Offset in the image of Loop A's first instruction (`+0x50a110a`): its
/// `call +0x50a1150` returns to [`RETURN_LOOP_A_RVA`].
pub const LOOP_A_RVA: usize = 0x50A_110A;
/// Offset in the image of Loop B's first instruction (`+0x50a112a`): its
/// `call +0x50a1150` returns to [`RETURN_LOOP_B_RVA`].
pub const LOOP_B_RVA: usize = 0x50A_112A;
/// Offset in the image of Loop A's return after `call +0x50a1150`
/// (`mov rcx, rsi; call +0x50a1190`).
pub const RETURN_LOOP_A_RVA: usize = 0x50A_1118;
/// Offset in the image of Loop B's return after `call +0x50a1150`.
pub const RETURN_LOOP_B_RVA: usize = 0x50A_1144;
/// The address the faulting read targets: `[rdi+0x1c]` with `rdi = 0`.
const FAULT_READ_ADDRESS: u64 = 0x1C;
/// `ExceptionInformation[0]` for a read.
const FAULT_READ_KIND: u64 = 0;
/// Offsets in the `0x30`-byte record (`[rsp+0x50]`).
const RECORD_ID_AT: usize = 0x00;
const RECORD_TYPE_AT: usize = 0x04;
const RECORD_COUNT_AT: usize = 0x24;
const RECORD_PTR_AT: usize = 0x28;
/// Length of the record logged as raw hex (covers the tag at `+0x14`, the
/// hash at `+0x18`, the tick at `+0x1c` and `sub` at `+0x20` too).
const RECORD_LEN: usize = 0x30;
/// The record's dispatch type that jumps to the sort `F0`.
const TYPE_SORT: u32 = 2;
/// Offsets in `F0`'s frame at the fault (`rsp`).
const RECORD_POINTER_AT: usize = 0x50;
const RETURN_ADDRESS_AT: usize = 0x78;
/// Addresses below this are never a mapped title pointer (the first 64 KiB
/// stay unallocated on Windows).
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// Stands in for an address below the image base (never a real RVA).
const NO_RVA: usize = usize::MAX;
/// Most record skips one process makes when skipping was asked for.
pub const SKIP_CAP: u32 = 4;

/// Where the sort faults, its byte checks, and how to return from it, as
/// addresses in the mapped image (`larp_game::hooks::TitleSortNull`).
#[derive(Debug, Clone, Copy)]
pub struct TitleSortNull {
    /// Base address of the mapped title image, for offsets in the log.
    pub base: usize,
    /// Size of the mapped title image in bytes, bounding the byte checks.
    pub image_size: usize,
    /// Absolute address of the element flag read (`+0x1e7923`).
    pub site: usize,
    /// Absolute address of the empty-count path (`+0x1e7a1d`), where a
    /// skipped record resumes.
    pub skip_to: usize,
    /// Absolute address of Loop A's first instruction (`+0x50a110a`).
    pub caller_loop_a: usize,
    /// Absolute address of Loop B's first instruction (`+0x50a112a`).
    pub caller_loop_b: usize,
    /// Whether a matched fault may mark the record and resume at `skip_to`.
    pub skip: bool,
    /// Bytes expected at `site` (the read, the branch, the step and the
    /// loop-back branch) before the handler is registered.
    pub expected_site: &'static [u8],
    /// Bytes expected at `skip_to` (the empty-count path).
    pub expected_skip: &'static [u8],
    /// Bytes expected at `caller_loop_a` (the count test, the call to the
    /// dispatcher and the call to the follow-up pass).
    pub expected_loop_a: &'static [u8],
    /// Bytes expected at `caller_loop_b` (the second caller loop).
    pub expected_loop_b: &'static [u8],
}

/// Checks the expected bytes at the four sites in `image`, in order (site,
/// skip, loop A, loop B). Offsets are positions in `image`; out-of-bounds
/// ranges and any differing byte fail closed.
pub fn check_sites(
    image: &[u8],
    site: usize,
    expected_site: &[u8],
    skip_to: usize,
    expected_skip: &[u8],
    caller_loop_a: usize,
    expected_loop_a: &[u8],
    caller_loop_b: usize,
    expected_loop_b: &[u8],
) -> Result<(), SiteMismatch> {
    check_named_sites(
        image,
        &[
            ("site", site, expected_site),
            ("skip", skip_to, expected_skip),
            ("loop A", caller_loop_a, expected_loop_a),
            ("loop B", caller_loop_b, expected_loop_b),
        ],
    )
}

fn site_range(
    guard: &TitleSortNull,
    name: &'static str,
    site: usize,
    expected: &[u8],
) -> Result<std::ops::Range<usize>, SiteMismatch> {
    let offset = site
        .checked_sub(guard.base)
        .ok_or(SiteMismatch::BeforeImage { site: name, address: site })?;
    let end = offset.checked_add(expected.len()).ok_or(SiteMismatch::OutOfBounds {
        site: name,
        offset,
        need: expected.len(),
        have: guard.image_size,
    })?;
    if end > guard.image_size {
        return Err(SiteMismatch::OutOfBounds {
            site: name,
            offset,
            need: expected.len(),
            have: guard.image_size,
        });
    }
    Ok(offset..end)
}

/// [`check_sites`] over the mapped image, using `guard.base` and
/// `guard.image_size` as bounds.
///
/// # Safety
/// `guard.base` is the base of the mapped title image of `guard.image_size`
/// bytes.
unsafe fn check_mapped(guard: &TitleSortNull) -> Result<(), SiteMismatch> {
    let site = site_range(guard, "site", guard.site, guard.expected_site)?;
    let skip = site_range(guard, "skip", guard.skip_to, guard.expected_skip)?;
    let loop_a = site_range(guard, "loop A", guard.caller_loop_a, guard.expected_loop_a)?;
    let loop_b = site_range(guard, "loop B", guard.caller_loop_b, guard.expected_loop_b)?;
    let end = site.end.max(skip.end).max(loop_a.end).max(loop_b.end);
    // SAFETY: as the function contract; `guard.base` is the mapped image of
    // `guard.image_size` bytes and `end <= image_size`.
    let image = unsafe { std::slice::from_raw_parts(guard.base as *const u8, end) };
    check_sites(
        image,
        site.start,
        guard.expected_site,
        skip.start,
        guard.expected_skip,
        loop_a.start,
        guard.expected_loop_a,
        loop_b.start,
        guard.expected_loop_b,
    )
}

/// Rva of `address` in the image at `base`, or [`NO_RVA`] when it lies below
/// the base.
fn rva_of(address: usize, base: usize) -> usize {
    address.checked_sub(base).unwrap_or(NO_RVA)
}

fn u32_at(bytes: &[u8; RECORD_LEN], offset: usize) -> Option<u32> {
    let slice: [u8; 4] = bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(slice))
}

fn u64_at(bytes: &[u8; RECORD_LEN], offset: usize) -> Option<u64> {
    let slice: [u8; 8] = bytes.get(offset..offset.checked_add(8)?)?.try_into().ok()?;
    Some(u64::from_le_bytes(slice))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Record {
    id: Option<u32>,
    kind: Option<u32>,
    count: Option<u32>,
    ptr: Option<u64>,
    raw: Option<[u8; RECORD_LEN]>,
}

impl Record {
    fn from_raw(raw: Option<[u8; RECORD_LEN]>) -> Self {
        let (id, kind, count, ptr) = match &raw {
            Some(bytes) => (
                u32_at(bytes, RECORD_ID_AT),
                u32_at(bytes, RECORD_TYPE_AT),
                u32_at(bytes, RECORD_COUNT_AT),
                u64_at(bytes, RECORD_PTR_AT),
            ),
            None => (None, None, None, None),
        };
        Self { id, kind, count, ptr, raw }
    }
}

/// Reads the `0x30`-byte record at `rec` only after confirming the bytes
/// are committed and readable.
fn read_record(rec: u64) -> Option<[u8; RECORD_LEN]> {
    if rec < MIN_VALID_ADDRESS || !readable_range(rec, RECORD_LEN) {
        return None;
    }
    // SAFETY: `readable_range` confirmed the RECORD_LEN bytes at `rec` are
    // committed and readable; `read_unaligned` accepts any alignment.
    Some(unsafe { (rec as *const [u8; RECORD_LEN]).read_unaligned() })
}

/// Writes `value` to the dword at `addr` only after confirming the bytes
/// are committed and writable (a read-only page would fault the handler
/// itself), so the handler never faults itself. The record's count is read
/// by other threads of the title, so the store is atomic; it publishes no
/// second flag and nothing here waits on a paired store, so `Relaxed` is
/// enough (the resume below only orders this thread).
fn write_u32(addr: u64, value: u32) -> bool {
    if addr < MIN_VALID_ADDRESS || addr % 4 != 0 || !writable_range(addr, std::mem::size_of::<u32>()) {
        return false;
    }
    // SAFETY: `writable_range` confirmed the 4 bytes at `addr` are committed
    // and writable, and `addr` is 4-byte aligned; `AtomicU32` has the layout
    // and alignment of `u32`.
    unsafe { (*(addr as *const AtomicU32)).store(value, Ordering::Relaxed) };
    true
}

/// The fault as the handler sees it, in image-relative terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FaultShape {
    /// `EXCEPTION_RECORD.ExceptionCode`.
    code: NTSTATUS,
    /// `EXCEPTION_RECORD.NumberParameters` (at least 2 for an access violation).
    parameters: u32,
    /// `ExceptionInformation[0]`: 0 is a read.
    read_kind: u64,
    /// `ExceptionInformation[1]`: the address read.
    read_address: u64,
    /// `Rip` relative to the image base.
    rip_rva: usize,
    /// `ExceptionAddress` relative to the image base.
    address_rva: usize,
    /// `Rdi`: the element pointer `F0` walks.
    rdi: u64,
    /// `Rdx`: the record's count.
    rdx: u64,
    /// `Rsi`: `ptr + count * 0x20`.
    rsi: u64,
    /// `Rax`: `count << 5`.
    rax: u64,
    /// The return address read from `[Rsp+0x78]`, relative to the image base.
    ret_rva: usize,
    /// The record pointer read from `[Rsp+0x50]`, 0 when unreadable.
    rec: u64,
    /// The fields of the record at `[Rsp+0x50]`.
    record: Record,
}

/// Whether `shape` is exactly the B19 crash: a read of `0x1c` at the sort's
/// flag test from the dispatcher with a record whose `type` is 2, whose
/// count is the one passed in `rdx`, and whose array pointer is null.
fn matches_shape(shape: &FaultShape) -> bool {
    if shape.code != EXCEPTION_ACCESS_VIOLATION || shape.parameters < 2 {
        return false;
    }
    if shape.read_kind != FAULT_READ_KIND || shape.read_address != FAULT_READ_ADDRESS {
        return false;
    }
    if shape.rip_rva != SITE_RVA || shape.address_rva != SITE_RVA {
        return false;
    }
    if shape.rdi != 0 {
        return false;
    }
    if shape.rdx == 0 || shape.rdx > u64::from(u32::MAX) {
        return false;
    }
    let expected_span = shape.rdx << 5;
    if shape.rsi != expected_span || shape.rax != expected_span {
        return false;
    }
    if !matches!(shape.ret_rva, RETURN_LOOP_A_RVA | RETURN_LOOP_B_RVA) {
        return false;
    }
    let record = &shape.record;
    // A second thread of the title that faults on the same record after a
    // skip wrote its count to 1 is still this shape: `rdx` was read before
    // the store, so accept a count already marked 1 while the registers
    // still say the original count.
    let count_matches =
        record.count == Some(shape.rdx as u32) || (shape.rdx > 1 && record.count == Some(1));
    record.kind == Some(TYPE_SORT) && count_matches && record.ptr == Some(0)
}

/// What the handler does with one exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Not ours: pass it on with no diagnostic.
    Pass,
    /// Ours, diagnostic only: log and pass it on.
    Report,
    /// Ours, skipping asked for and within the cap: mark the record and
    /// resume at the empty-count path.
    Skip,
    /// Ours, but the process used its skips: log once and pass it on.
    CapReached,
}

fn step(shape: &FaultShape, skip: bool, skipped: u32) -> Step {
    if !matches_shape(shape) {
        return Step::Pass;
    }
    if !skip {
        return Step::Report;
    }
    if skipped >= SKIP_CAP {
        return Step::CapReached;
    }
    Step::Skip
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    tid: u32,
    rdi: u64,
    rdx: u64,
    rsi: u64,
    rax: u64,
    ret_rva: usize,
    rec: u64,
    record: Record,
}

fn snapshot_of(shape: &FaultShape, tid: u32) -> Snapshot {
    Snapshot {
        tid,
        rdi: shape.rdi,
        rdx: shape.rdx,
        rsi: shape.rsi,
        rax: shape.rax,
        ret_rva: shape.ret_rva,
        rec: shape.rec,
        record: shape.record,
    }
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

/// `None` as "unreadable", `Some` as hex.
struct DescribeU32(Option<u32>);

impl fmt::Display for DescribeU32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(value) => write!(f, "{value:#x}"),
            None => f.write_str("unreadable"),
        }
    }
}

/// An image offset as `title+0x...`, or "unreadable" for [`NO_RVA`].
struct DescribeRva(usize);

impl fmt::Display for DescribeRva {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == NO_RVA {
            f.write_str("unreadable")
        } else {
            write!(f, "title+{:#x}", self.0)
        }
    }
}

/// A record's raw bytes as hex, or "unreadable".
struct DescribeRaw(Option<[u8; RECORD_LEN]>);

impl fmt::Display for DescribeRaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(bytes) = self.0 else {
            return f.write_str("unreadable");
        };
        for (i, byte) in bytes.iter().enumerate() {
            if i > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// One snapshot as the handler's log lines print it. `fmt::Display` formats
/// into the deferred log's stack buffer, so the handler allocates nothing.
struct Describe<'a>(&'a Snapshot);

impl fmt::Display for Describe<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.0;
        let r = &s.record;
        write!(
            f,
            "tid={:#x} rdi={:#x} rdx={:#x} rsi={:#x} rax={:#x} ret={} rec={:#x} id={} type={} count={} ptr={} raw=[{}]",
            s.tid,
            s.rdi,
            s.rdx,
            s.rsi,
            s.rax,
            DescribeRva(s.ret_rva),
            s.rec,
            DescribeU32(r.id),
            DescribeU32(r.kind),
            DescribeU32(r.count),
            DescribeHex(r.ptr),
            DescribeRaw(r.raw),
        )
    }
}

/// The guard the handler acts for: set before the handler is registered (so
/// the handler never sees half an install), and taken back when the
/// registration fails, so that a later install can try again. Null: none.
static GUARD: AtomicPtr<TitleSortNull> = AtomicPtr::new(null_mut());
/// Matched faults logged since process start.
static HITS: AtomicU32 = AtomicU32::new(0);
/// Skips made since process start, capped at [`SKIP_CAP`].
static SKIPPED: AtomicU32 = AtomicU32::new(0);
/// Whether the cap-reached line has been logged.
static CAP_SAID: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its site.
    unsafe { handle(info) }
}

/// The handler's work: recognize the exact crash shape, snapshot the record,
/// and (when asked and still under the cap) mark the record and resume at
/// the empty-count path.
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
    if record.ExceptionCode != EXCEPTION_ACCESS_VIOLATION {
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
    let rip_rva = rva_of(rip, guard.base);
    if rip_rva != SITE_RVA {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let exception_address = record.ExceptionAddress as usize;
    let address_rva = rva_of(exception_address, guard.base);
    if address_rva != SITE_RVA || record.NumberParameters < 2 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let read_kind = record.ExceptionInformation[0] as u64;
    let read_address = record.ExceptionInformation[1] as u64;
    if read_kind != FAULT_READ_KIND || read_address != FAULT_READ_ADDRESS {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // Register-only rejection before the stack and record probes below.
    let rdx = context.Rdx;
    if context.Rdi != 0 || rdx == 0 || rdx > u64::from(u32::MAX) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let span = rdx << 5;
    if context.Rsi != span || context.Rax != span {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let rsp = context.Rsp;
    let ret = add(rsp, RETURN_ADDRESS_AT).and_then(read_qword);
    let rec = add(rsp, RECORD_POINTER_AT).and_then(read_qword);
    let shape = FaultShape {
        code: record.ExceptionCode,
        parameters: record.NumberParameters,
        read_kind,
        read_address,
        rip_rva,
        address_rva,
        rdi: context.Rdi,
        rdx: context.Rdx,
        rsi: context.Rsi,
        rax: context.Rax,
        ret_rva: ret.map_or(NO_RVA, |ret| rva_of(ret as usize, guard.base)),
        rec: rec.unwrap_or(0),
        record: Record::from_raw(rec.and_then(read_record)),
    };
    // SAFETY: `GetCurrentThreadId` takes no arguments and returns this
    // thread's id.
    let tid = unsafe { GetCurrentThreadId() };
    loop {
        let skipped = SKIPPED.load(Ordering::Relaxed);
        match step(&shape, guard.skip, skipped) {
            Step::Pass => return EXCEPTION_CONTINUE_SEARCH,
            Step::Report => {
                let hit = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                let snapshot = snapshot_of(&shape, tid);
                larp_core::deferred_log::log(format_args!(
                    "title sort null: corrupt sort record at {}, hit {} not skipped (skip off), fault goes on: {}",
                    DescribeRva(rip_rva),
                    hit,
                    Describe(&snapshot)
                ));
                return EXCEPTION_CONTINUE_SEARCH;
            }
            Step::Skip => {
                if SKIPPED
                    .compare_exchange_weak(skipped, skipped.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    let hit = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                    let snapshot = snapshot_of(&shape, tid);
                    let marked = add(shape.rec, RECORD_COUNT_AT).is_some_and(|at| write_u32(at, 1));
                    if !marked {
                        larp_core::deferred_log::log(format_args!(
                            "title sort null: could not mark the record's count at {}, hit {}, fault goes on: {}",
                            DescribeRva(rip_rva),
                            hit,
                            Describe(&snapshot)
                        ));
                        return EXCEPTION_CONTINUE_SEARCH;
                    }
                    context.Rsi = 0;
                    context.R12 = 0;
                    context.R15 = 0;
                    context.Rax = 0;
                    context.Rip = guard.skip_to as u64;
                    larp_core::deferred_log::log(format_args!(
                        "title sort null: skipped corrupt sort record {} of {} at {}, hit {}, count marked 1, resumed at {}: {}",
                        skipped.saturating_add(1),
                        SKIP_CAP,
                        DescribeRva(rip_rva),
                        hit,
                        DescribeRva(rva_of(guard.skip_to, guard.base)),
                        Describe(&snapshot)
                    ));
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
            Step::CapReached => {
                let hit = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                if !CAP_SAID.swap(true, Ordering::Relaxed) {
                    let snapshot = snapshot_of(&shape, tid);
                    larp_core::deferred_log::log(format_args!(
                        "title sort null: skip cap of {} reached at {}, hit {}, fault goes on: {}",
                        SKIP_CAP,
                        DescribeRva(rip_rva),
                        hit,
                        Describe(&snapshot)
                    ));
                }
                return EXCEPTION_CONTINUE_SEARCH;
            }
        }
    }
}

/// What [`install`] did.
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

/// Puts the handler in, once, after checking the image's bytes at all four
/// sites.
///
/// # Safety
/// `guard` is for the mapped image at `guard.base` of `guard.image_size`
/// bytes: the sites are readable there for as long as a handler is
/// registered, and `guard.skip_to` is the empty-count path for that image.
pub unsafe fn install(guard: TitleSortNull) -> Install {
    // SAFETY: as the function contract; `check_mapped` bounds its reads by
    // `guard.image_size`.
    if let Err(mismatch) = unsafe { check_mapped(&guard) } {
        return Install::ImageMismatch(mismatch);
    }
    install_with(guard, |handler| {
        // Ahead of the crash report's handler, which reports this fault as a
        // first-chance exception; every non-matching exception goes on to the search.
        // SAFETY: the handler reads validated memory and changes the context
        // only for a matched fault with skipping asked for.
        unsafe { AddVectoredExceptionHandler(1, handler) }
    })
}

/// [`install`]'s registration passed in: `register` registers the handler it
/// is given and returns the system's cookie, null on failure.
///
/// Serialized: the guard is published before the system registers the
/// handler, and a registration that fails takes it back. The exception path
/// never takes this lock, so a fault stays lock-free.
static INSTALL_LOCK: Mutex<()> = Mutex::new(());

fn install_with(
    guard: TitleSortNull,
    register: impl FnOnce(PVECTORED_EXCEPTION_HANDLER) -> *mut c_void,
) -> Install {
    let _guard = INSTALL_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let fresh = Box::into_raw(Box::new(guard));
    if GUARD
        .compare_exchange(null_mut(), fresh, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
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
    use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

    const BASE: usize = 0x7FF8_B000_0000;
    const SITE: usize = SITE_RVA;
    const SKIP: usize = SKIP_TO_RVA;
    const LOOP_A: usize = LOOP_A_RVA;
    const LOOP_B: usize = LOOP_B_RVA;
    const SITE_BYTES: &[u8] = &[
        0xF6, 0x47, 0x1C, 0x04, 0x74, 0x0B, 0x48, 0x83, 0xC7, 0x20, 0x48, 0x39, 0xC7, 0x75, 0xF1,
    ];
    const SKIP_BYTES: &[u8] = &[
        0x49, 0x89, 0xF7, 0x49, 0x89, 0xF4, 0x48, 0x39, 0xF7, 0x0F, 0x84, 0xA5, 0x00, 0x00, 0x00,
    ];
    const LOOP_A_BYTES: &[u8] = &[
        0x83, 0x7E, 0x24, 0x02, 0x7C, 0xF0, 0x48, 0x89, 0xF1, 0xE8, 0x38, 0x00, 0x00, 0x00, 0x48, 0x89, 0xF1, 0xE8, 0x70,
        0x00, 0x00, 0x00, 0xEB, 0xDE,
    ];
    const LOOP_B_BYTES: &[u8] = &[
        0x83, 0x7E, 0x24, 0x02, 0x7D, 0x0C, 0x48, 0x83, 0xC6, 0x30, 0x48, 0x83, 0xC7, 0xD0, 0x75, 0xF0, 0xEB, 0x0A, 0x48,
        0x89, 0xF1, 0xE8, 0x0C, 0x00, 0x00, 0x00, 0xEB, 0xEA,
    ];
    const SITE_AT: usize = 0x10;
    const SKIP_AT: usize = 0x30;
    const LOOP_A_AT: usize = 0x40;
    const LOOP_B_AT: usize = 0x60;
    const IMAGE_LEN: usize = 0x90;

    /// The lock the tests of the process-wide `GUARD` share: Rust runs tests
    /// in parallel threads. Resetting the global leaks the guard rather than
    /// freeing it, so a handler an earlier test registered cannot read a freed box.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        let guard = TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        GUARD.store(null_mut(), Ordering::Release);
        HITS.store(0, Ordering::Relaxed);
        SKIPPED.store(0, Ordering::Relaxed);
        CAP_SAID.store(false, Ordering::Relaxed);
        guard
    }

    fn guard(skip: bool) -> TitleSortNull {
        TitleSortNull {
            base: BASE,
            image_size: 0x5F4_0000,
            site: BASE + SITE,
            skip_to: BASE + SKIP,
            caller_loop_a: BASE + LOOP_A,
            caller_loop_b: BASE + LOOP_B,
            skip,
            expected_site: SITE_BYTES,
            expected_skip: SKIP_BYTES,
            expected_loop_a: LOOP_A_BYTES,
            expected_loop_b: LOOP_B_BYTES,
        }
    }

    fn synthetic_image() -> Vec<u8> {
        let mut image = vec![0u8; IMAGE_LEN];
        image[SITE_AT..SITE_AT + SITE_BYTES.len()].copy_from_slice(SITE_BYTES);
        image[SKIP_AT..SKIP_AT + SKIP_BYTES.len()].copy_from_slice(SKIP_BYTES);
        image[LOOP_A_AT..LOOP_A_AT + LOOP_A_BYTES.len()].copy_from_slice(LOOP_A_BYTES);
        image[LOOP_B_AT..LOOP_B_AT + LOOP_B_BYTES.len()].copy_from_slice(LOOP_B_BYTES);
        image
    }

    /// The guard pointed at the live synthetic image, used for `check_mapped`.
    fn mapped_guard(image: &[u8]) -> TitleSortNull {
        let base = image.as_ptr() as usize;
        TitleSortNull {
            base,
            image_size: image.len(),
            site: base + SITE_AT,
            skip_to: base + SKIP_AT,
            caller_loop_a: base + LOOP_A_AT,
            caller_loop_b: base + LOOP_B_AT,
            skip: false,
            expected_site: SITE_BYTES,
            expected_skip: SKIP_BYTES,
            expected_loop_a: LOOP_A_BYTES,
            expected_loop_b: LOOP_B_BYTES,
        }
    }

    #[test]
    fn site_byte_checks_accept_the_expected_bytes_and_reject_any_difference() {
        let image = synthetic_image();
        assert_eq!(
            check_sites(
                &image,
                SITE_AT,
                SITE_BYTES,
                SKIP_AT,
                SKIP_BYTES,
                LOOP_A_AT,
                LOOP_A_BYTES,
                LOOP_B_AT,
                LOOP_B_BYTES
            ),
            Ok(())
        );
        for (name, at, bytes) in [
            ("site", SITE_AT, SITE_BYTES),
            ("skip", SKIP_AT, SKIP_BYTES),
            ("loop A", LOOP_A_AT, LOOP_A_BYTES),
            ("loop B", LOOP_B_AT, LOOP_B_BYTES),
        ] {
            for i in 0..bytes.len() {
                let mut changed = image.clone();
                changed[at + i] ^= 0x01;
                assert_eq!(
                    check_sites(
                        &changed,
                        SITE_AT,
                        SITE_BYTES,
                        SKIP_AT,
                        SKIP_BYTES,
                        LOOP_A_AT,
                        LOOP_A_BYTES,
                        LOOP_B_AT,
                        LOOP_B_BYTES
                    ),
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
    }

    #[test]
    fn site_byte_checks_reject_offsets_outside_the_image() {
        let image = synthetic_image();
        assert_eq!(
            check_sites(&image, 0x84, SITE_BYTES, SKIP_AT, SKIP_BYTES, LOOP_A_AT, LOOP_A_BYTES, LOOP_B_AT, LOOP_B_BYTES),
            Err(SiteMismatch::OutOfBounds {
                site: "site",
                offset: 0x84,
                need: SITE_BYTES.len(),
                have: IMAGE_LEN,
            })
        );
        assert_eq!(
            check_sites(&image, SITE_AT, SITE_BYTES, 0x8C, SKIP_BYTES, LOOP_A_AT, LOOP_A_BYTES, LOOP_B_AT, LOOP_B_BYTES),
            Err(SiteMismatch::OutOfBounds {
                site: "skip",
                offset: 0x8C,
                need: SKIP_BYTES.len(),
                have: IMAGE_LEN,
            })
        );
        assert_eq!(
            check_sites(
                &image,
                SITE_AT,
                SITE_BYTES,
                SKIP_AT,
                SKIP_BYTES,
                LOOP_A_AT,
                LOOP_A_BYTES,
                0x78,
                LOOP_B_BYTES
            ),
            Err(SiteMismatch::OutOfBounds {
                site: "loop B",
                offset: 0x78,
                need: LOOP_B_BYTES.len(),
                have: IMAGE_LEN,
            })
        );
        assert!(matches!(
            check_sites(
                &image,
                usize::MAX,
                SITE_BYTES,
                SKIP_AT,
                SKIP_BYTES,
                LOOP_A_AT,
                LOOP_A_BYTES,
                LOOP_B_AT,
                LOOP_B_BYTES
            ),
            Err(SiteMismatch::OutOfBounds { site: "site", .. })
        ));
    }

    #[test]
    fn mapped_check_reads_the_expected_bytes_and_fails_closed() {
        let image = synthetic_image();
        let valid = mapped_guard(&image);
        // SAFETY: `valid` names the live synthetic image of its size.
        assert_eq!(unsafe { check_mapped(&valid) }, Ok(()));

        let mut changed = image.clone();
        changed[LOOP_B_AT + 21] ^= 0x80;
        // SAFETY: names the live changed image of the same size.
        assert_eq!(
            unsafe { check_mapped(&mapped_guard(&changed)) },
            Err(SiteMismatch::Byte {
                site: "loop B",
                offset: LOOP_B_AT + 21,
                expected: 0xE8,
                found: 0x68,
            })
        );

        let base = image.as_ptr() as usize;
        let mut below = valid;
        below.base = base + 0x20;
        // SAFETY: the base is higher than before, so every offset is below it;
        // no memory is read.
        assert_eq!(
            unsafe { check_mapped(&below) },
            Err(SiteMismatch::BeforeImage {
                site: "site",
                address: base + SITE_AT,
            })
        );

        let mut short = valid;
        short.image_size = SKIP_AT;
        // SAFETY: the short bound is checked before any read.
        assert_eq!(
            unsafe { check_mapped(&short) },
            Err(SiteMismatch::OutOfBounds {
                site: "skip",
                offset: SKIP_AT,
                need: SKIP_BYTES.len(),
                have: SKIP_AT,
            })
        );
    }

    fn record_bytes() -> [u8; RECORD_LEN] {
        let mut bytes = [0u8; RECORD_LEN];
        bytes[RECORD_ID_AT..RECORD_ID_AT + 4].copy_from_slice(&3u32.to_le_bytes());
        bytes[RECORD_TYPE_AT..RECORD_TYPE_AT + 4].copy_from_slice(&2u32.to_le_bytes());
        bytes[RECORD_COUNT_AT..RECORD_COUNT_AT + 4].copy_from_slice(&8u32.to_le_bytes());
        // The array pointer at +0x28 stays zero.
        bytes
    }

    fn matching() -> FaultShape {
        FaultShape {
            code: EXCEPTION_ACCESS_VIOLATION,
            parameters: 2,
            read_kind: 0,
            read_address: FAULT_READ_ADDRESS,
            rip_rva: SITE,
            address_rva: SITE,
            rdi: 0,
            rdx: 8,
            rsi: 8 << 5,
            rax: 8 << 5,
            ret_rva: RETURN_LOOP_A_RVA,
            rec: 0xD2FE_2BC20,
            record: Record::from_raw(Some(record_bytes())),
        }
    }

    fn changed(change: impl FnOnce(&mut FaultShape)) -> FaultShape {
        let mut shape = matching();
        change(&mut shape);
        shape
    }

    #[test]
    fn matches_shape_accepts_only_the_exact_crash_shape() {
        assert!(matches_shape(&matching()));
        let mut loop_b = matching();
        loop_b.ret_rva = RETURN_LOOP_B_RVA;
        assert!(matches_shape(&loop_b), "Loop B's return is the same fault");
        let mut count_one = matching();
        count_one.rdx = 1;
        count_one.rsi = 1 << 5;
        count_one.rax = 1 << 5;
        count_one.record.count = Some(1);
        assert!(matches_shape(&count_one), "any positive count matches when consistent");

        for (name, shape) in [
            ("code", changed(|s| s.code = EXCEPTION_BREAKPOINT)),
            ("parameters", changed(|s| s.parameters = 1)),
            ("read kind", changed(|s| s.read_kind = 1)),
            ("read address", changed(|s| s.read_address = 0x18)),
            ("rip", changed(|s| s.rip_rva = SITE + 1)),
            ("rip below base", changed(|s| s.rip_rva = NO_RVA)),
            ("exception address", changed(|s| s.address_rva = SITE + 4)),
            ("rdi", changed(|s| s.rdi = 1)),
            ("rdx zero", changed(|s| s.rdx = 0)),
            ("rdx past u32", changed(|s| {
                s.rdx = 1 << 32;
                s.rsi = s.rdx << 5;
                s.rax = s.rdx << 5;
                s.record.count = Some(0);
            })),
            ("rsi", changed(|s| s.rsi = (8 << 5) + 0x20)),
            ("rax", changed(|s| s.rax = 0)),
            ("return A low", changed(|s| s.ret_rva = RETURN_LOOP_A_RVA - 5)),
            ("return B call", changed(|s| s.ret_rva = RETURN_LOOP_B_RVA + 2)),
            ("return unreadable", changed(|s| s.ret_rva = NO_RVA)),
            ("record type", changed(|s| s.record.kind = Some(3))),
            ("record type unreadable", changed(|s| s.record = Record::from_raw(None))),
            ("record count", changed(|s| s.record.count = Some(7))),
            ("record ptr null type", changed(|s| s.record.kind = None)),
            ("record ptr", changed(|s| s.record.ptr = Some(0x1000))),
            ("record ptr unreadable", changed(|s| s.record.ptr = None)),
        ] {
            assert!(!matches_shape(&shape), "{name}");
        }
    }

    #[test]
    fn step_reports_skips_below_the_cap_and_hands_on_at_it() {
        let good = matching();
        let mut bad = good;
        bad.record.ptr = Some(0x8000);
        assert_eq!(step(&bad, true, 0), Step::Pass);
        // Diagnostic mode never skips, whatever the count.
        assert_eq!(step(&good, false, 0), Step::Report);
        assert_eq!(step(&good, false, SKIP_CAP), Step::Report);
        // Skip mode skips below the cap and reports at it.
        assert_eq!(step(&good, true, 0), Step::Skip);
        assert_eq!(step(&good, true, SKIP_CAP - 1), Step::Skip);
        assert_eq!(step(&good, true, SKIP_CAP), Step::CapReached);
        assert_eq!(step(&good, true, SKIP_CAP + 1), Step::CapReached);
    }

    #[test]
    fn write_u32_refuses_low_and_misaligned_addresses_and_stores_readable_ones() {
        assert!(!write_u32(0, 1));
        assert!(!write_u32(0x24, 1));
        let mut words = [8u32; 4];
        let addr = words.as_mut_ptr() as u64;
        assert!(write_u32(addr + 4, 1));
        assert_eq!(words[1], 1);
        assert_eq!(words[0], 8);
        assert!(!write_u32(addr + 1, 1), "misaligned stores are refused");
    }

    #[test]
    fn snapshot_reads_the_record_and_marks_missing_fields_unreadable() {
        let shape = matching();
        let snap = snapshot_of(&shape, 0xA78);
        assert_eq!(snap.tid, 0xA78);
        assert_eq!(snap.rec, 0xD2FE_2BC20);
        assert_eq!(snap.record.id, Some(3));
        assert_eq!(snap.record.kind, Some(2));
        assert_eq!(snap.record.count, Some(8));
        assert_eq!(snap.record.ptr, Some(0));
        assert_eq!(snap.record.raw, Some(record_bytes()));
        let line = Describe(&snap).to_string();
        let mut raw = String::new();
        for (i, byte) in record_bytes().iter().enumerate() {
            if i > 0 {
                raw.push(' ');
            }
            raw.push_str(&format!("{byte:02x}"));
        }
        assert_eq!(raw.len(), RECORD_LEN * 3 - 1);
        for part in [
            "tid=0xa78",
            "rdi=0x0",
            "rdx=0x8",
            "rsi=0x100",
            "rax=0x100",
            "ret=title+0x50a1118",
            "rec=0xd2fe2bc20",
            "id=0x3",
            "type=0x2",
            "count=0x8",
            "ptr=0x0",
        ] {
            assert!(line.contains(part), "missing {part:?} in {line}");
        }
        assert!(line.contains(&format!("raw=[{raw}]")), "missing the raw dump in {line}");

        let empty = snapshot_of(
            &FaultShape {
                record: Record::from_raw(None),
                ret_rva: NO_RVA,
                rec: 0,
                ..shape
            },
            1,
        );
        assert_eq!(empty.record.id, None);
        assert_eq!(empty.record.kind, None);
        assert_eq!(empty.record.count, None);
        assert_eq!(empty.record.ptr, None);
        let line = Describe(&empty).to_string();
        for part in [
            "ret=unreadable",
            "rec=0x0",
            "id=unreadable",
            "type=unreadable",
            "count=unreadable",
            "ptr=unreadable",
            "raw=[unreadable]",
        ] {
            assert!(line.contains(part), "missing {part:?} in {line}");
        }
    }

    #[derive(Debug, Clone, Copy)]
    struct FaultSpec {
        code: NTSTATUS,
        rip: usize,
        address: usize,
        read_kind: u64,
        read_address: u64,
        rdx: u64,
        rsi: u64,
        rax: u64,
        rdi: u64,
        ret: usize,
        rec_type: u32,
        rec_count: u32,
        rec_ptr: u64,
    }

    fn matching_fault() -> FaultSpec {
        FaultSpec {
            code: EXCEPTION_ACCESS_VIOLATION,
            rip: BASE + SITE,
            address: BASE + SITE,
            read_kind: 0,
            read_address: FAULT_READ_ADDRESS,
            rdx: 8,
            rsi: 8 << 5,
            rax: 8 << 5,
            rdi: 0,
            ret: BASE + RETURN_LOOP_A_RVA,
            rec_type: 2,
            rec_count: 8,
            rec_ptr: 0,
        }
    }

    #[repr(align(16))]
    struct AlignedRecord([u8; RECORD_LEN]);

    struct Outcome {
        action: i32,
        rip: u64,
        rax: u64,
        rsi: u64,
        r12: u64,
        r15: u64,
        rec: [u8; RECORD_LEN],
    }

    /// `on_fault` with a fabricated access violation: what it returns, the
    /// context it leaves and the record after the call.
    fn run_fault(spec: &FaultSpec) -> Outcome {
        let mut stack = vec![0u64; 0x80 / 8];
        let mut rec = AlignedRecord([0u8; RECORD_LEN]);
        rec.0[RECORD_ID_AT..RECORD_ID_AT + 4].copy_from_slice(&3u32.to_le_bytes());
        rec.0[RECORD_TYPE_AT..RECORD_TYPE_AT + 4].copy_from_slice(&spec.rec_type.to_le_bytes());
        rec.0[RECORD_COUNT_AT..RECORD_COUNT_AT + 4].copy_from_slice(&spec.rec_count.to_le_bytes());
        rec.0[RECORD_PTR_AT..RECORD_PTR_AT + 8].copy_from_slice(&spec.rec_ptr.to_le_bytes());
        stack[RECORD_POINTER_AT / 8] = rec.0.as_ptr() as u64;
        stack[RETURN_ADDRESS_AT / 8] = spec.ret as u64;
        // SAFETY: zero is a valid value for every field used below.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rip = spec.rip as u64;
        context.Rsp = stack.as_ptr() as u64;
        context.Rdx = spec.rdx;
        context.Rsi = spec.rsi;
        context.Rax = spec.rax;
        context.Rdi = spec.rdi;
        context.R12 = 0x1212;
        context.R15 = 0x1515;
        // SAFETY: as above; only the parameters and address are set.
        let mut exception: EXCEPTION_RECORD = unsafe { std::mem::zeroed() };
        exception.ExceptionCode = spec.code;
        exception.ExceptionAddress = spec.address as *mut c_void;
        exception.NumberParameters = 2;
        exception.ExceptionInformation[0] = spec.read_kind as usize;
        exception.ExceptionInformation[1] = spec.read_address as usize;
        let mut info = EXCEPTION_POINTERS {
            ExceptionRecord: &mut exception,
            ContextRecord: &mut context,
        };
        // SAFETY: the record, context and stack live across the call.
        let action = unsafe { on_fault(&mut info) };
        Outcome {
            action,
            rip: context.Rip,
            rax: context.Rax,
            rsi: context.Rsi,
            r12: context.R12,
            r15: context.R15,
            rec: rec.0,
        }
    }

    fn stored_count(rec: &[u8; RECORD_LEN]) -> u32 {
        u32::from_le_bytes(rec[RECORD_COUNT_AT..RECORD_COUNT_AT + 4].try_into().unwrap())
    }

    #[test]
    fn install_registers_once_and_reports_refused_registrations() {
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
        assert_eq!(
            install_with(guard(false), |_| panic!("an install already in place registers nothing")),
            Install::AlreadyInstalled
        );
    }

    #[test]
    fn diagnostic_mode_logs_and_passes_the_matching_fault_on() {
        let _serial = serial();
        assert_eq!(
            install_with(guard(false), |_| std::ptr::dangling_mut::<c_void>()),
            Install::Done
        );
        let spec = matching_fault();
        let out = run_fault(&spec);
        assert_eq!(out.action, EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(out.rip, spec.rip as u64, "the context is left as it was");
        assert_eq!((out.rsi, out.rax, out.r12, out.r15), (8 << 5, 8 << 5, 0x1212, 0x1515));
        assert_eq!(stored_count(&out.rec), 8, "the record is untouched");
        assert_eq!(HITS.load(Ordering::Relaxed), 1);
        assert_eq!(SKIPPED.load(Ordering::Relaxed), 0);

        // Loop B's return is the same fault and is reported too.
        let mut loop_b = matching_fault();
        loop_b.ret = BASE + RETURN_LOOP_B_RVA;
        assert_eq!(run_fault(&loop_b).action, EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(HITS.load(Ordering::Relaxed), 2);

        // Every near miss is passed on without counting as a hit.
        let before = HITS.load(Ordering::Relaxed);
        for (name, changed_spec) in [
            ("breakpoint", FaultSpec { code: EXCEPTION_BREAKPOINT, ..spec }),
            ("write kind", FaultSpec { read_kind: 1, ..spec }),
            ("read address", FaultSpec { read_address: 0x18, ..spec }),
            ("rip", FaultSpec { rip: BASE + SITE + 1, ..spec }),
            ("exception address", FaultSpec { address: BASE + SITE + 1, ..spec }),
            ("below base", FaultSpec { rip: BASE, address: BASE, ..spec }),
            ("rdi", FaultSpec { rdi: 0x1000, ..spec }),
            ("count zero", FaultSpec { rdx: 0, rsi: 0, rax: 0, rec_count: 0, ..spec }),
            ("rsi", FaultSpec { rsi: 0x120, ..spec }),
            ("rax", FaultSpec { rax: 0, ..spec }),
            ("return", FaultSpec { ret: BASE + LOOP_A, ..spec }),
            ("record type", FaultSpec { rec_type: 3, ..spec }),
            ("record count", FaultSpec { rec_count: 7, ..spec }),
            ("record ptr", FaultSpec { rec_ptr: 0x1000, ..spec }),
        ] {
            let out = run_fault(&changed_spec);
            assert_eq!(out.action, EXCEPTION_CONTINUE_SEARCH, "{name}");
            assert_eq!(out.rip, changed_spec.rip as u64, "{name}");
        }
        assert_eq!(HITS.load(Ordering::Relaxed), before, "no near miss counts as a hit");
    }

    #[test]
    fn skip_mode_marks_the_record_resumes_at_the_empty_path_and_stops_at_the_cap() {
        let _serial = serial();
        assert_eq!(install_with(guard(true), |_| std::ptr::dangling_mut::<c_void>()), Install::Done);
        let spec = matching_fault();
        for n in 0..SKIP_CAP {
            let out = run_fault(&spec);
            assert_eq!(out.action, EXCEPTION_CONTINUE_EXECUTION, "skip {n}");
            assert_eq!(out.rip, (BASE + SKIP) as u64);
            assert_eq!((out.rsi, out.rax, out.r12, out.r15), (0, 0, 0, 0), "skip {n}");
            assert_eq!(stored_count(&out.rec), 1, "skip {n}");
            assert_eq!(SKIPPED.load(Ordering::Relaxed), n + 1);
        }
        assert_eq!(HITS.load(Ordering::Relaxed), SKIP_CAP);

        let past = run_fault(&spec);
        assert_eq!(past.action, EXCEPTION_CONTINUE_SEARCH, "past the cap the fault goes on");
        assert_eq!(past.rip, spec.rip as u64, "with its own rip");
        assert_eq!(stored_count(&past.rec), 8, "and an untouched record");
        assert_eq!(SKIPPED.load(Ordering::Relaxed), SKIP_CAP);
        assert_eq!(HITS.load(Ordering::Relaxed), SKIP_CAP + 1);
        assert!(CAP_SAID.load(Ordering::Relaxed), "the cap is reported once");

        let again = run_fault(&spec);
        assert_eq!(again.action, EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(SKIPPED.load(Ordering::Relaxed), SKIP_CAP);
    }
}
