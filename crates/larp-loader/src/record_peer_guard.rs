//! The title's record peer update, diagnosed (and optionally skipped past)
//! on a corrupt peer pointer (crash `larp-image+0x26284d5`).
//!
//! The title's worker job table (`image+0x9429810..+0x9439710`, 2040 entries
//! of `0x20` bytes, the token at entry `+0x10`) points at `0x130`-byte
//! records (`rsi`). The record's `+0x80` is a nullable pointer to a peer
//! control block; the leaf at `+0x2628250` loads it at `+0x26284ac`
//! (`mov r8, [rsi+0x80]; test r8, r8; je +0x2628513`), skips a token gate,
//! then reads `[r8+0x91]` (`+0x26284d5`), raises it with a `lock cmpxchg`
//! (`+0x26284e2`), and may clear bit 5 of `[r8+0x94]` with a `lock and`
//! (`+0x262850a`). Three observed crashes faulted at `+0x26284d5` reading
//! `r8+0x91` with `r8` a power of two (`0x8000`, `0x80000000`,
//! `0x800000000`) while the record's vtable, id, state bytes and table
//! entry were intact: a single field of the record was overwritten.
//!
//! This module adds an independent vectored exception handler that
//! recognizes only an access violation at those three instructions whose
//! `r8` is below the first page or whose `r8+0x91` span is not committed
//! and readable (by `VirtualQuery`), snapshots the record, its token and
//! (when the token lies in the static job table) that entry and its
//! neighbors safely, and logs one structured line. By default the fault
//! then goes on to the search as it would (`EXCEPTION_CONTINUE_SEARCH`),
//! leaving the existing crash report in place. When `LARP_RECORD_PEER_SKIP=1`
//! asked for skipping, up to [`SKIP_CAP`] matched faults per process resume
//! at `+0x2628513` (`mov al, [rsi+0x94]`, as if the peer pointer were null),
//! turning that crash into a log line and a run that continues. Skipping
//! masks the symptom and is capped so a widely damaged table still ends the
//! process. The handler acts only where the image's bytes at the branch,
//! the faulting sequence and the resume point match the table byte for byte.

use std::ffi::c_void;
use std::fmt;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    PVECTORED_EXCEPTION_HANDLER,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::table_clear_guard::{SiteMismatch, add, check_named_sites, read_qword, read_u32, readable_range};

/// Field offsets in the record (`rsi`).
const RECORD_VTABLE_AT: usize = 0x0;
const RECORD_FIELD20_AT: usize = 0x20;
const RECORD_FIELD28_AT: usize = 0x28;
const RECORD_PEER_AT: usize = 0x80;
const RECORD_ID_AT: usize = 0x88;
const RECORD_STATE_AT: usize = 0x90;
const RECORD_STATE_BYTES_AT: usize = 0x94;
/// Offsets in the token (`rdi`, entry `+0x10` of the job table).
const TOKEN0_AT: usize = 0x0;
const TOKEN1_AT: usize = 0x8;
/// The title's three instructions use the peer pointer at `+0x91` and
/// `+0x94`; a usable pointer must cover both bytes.
const PEER_FIRST_AT: usize = 0x91;
const PEER_SPAN: usize = 4;
/// Addresses below this are never a mapped title pointer (the first 64 KiB
/// stay unallocated on Windows).
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// Most peer skips one process makes when skipping was asked for.
pub const SKIP_CAP: u32 = 4;
/// The title's static job table in `.data`: 2040 entries of `0x20` bytes,
/// each entry's token at `+0x10`.
const TABLE_BEGIN_AT: usize = 0x942_9810;
const TABLE_END_AT: usize = 0x943_9710;
const TABLE_ENTRY: usize = 0x20;
const TABLE_TOKEN_AT: usize = 0x10;

/// Where the record peer update faults, its byte checks, and how to return
/// from it, as addresses in the mapped image (`larp_game::hooks::RecordPeer`).
#[derive(Debug, Clone, Copy)]
pub struct RecordPeer {
    /// Base address of the mapped title image, for offsets in the log.
    pub base: usize,
    /// Size of the mapped title image in bytes, bounding the byte checks.
    pub image_size: usize,
    /// Absolute address of the peer load and branch (`+0x26284ac`).
    pub site_branch: usize,
    /// Absolute address of the peer byte read (`mov cl, [r8+0x91]`).
    pub site_read: usize,
    /// Absolute address of the locked compare-exchange on the peer byte.
    pub site_lock: usize,
    /// Absolute address of the locked bit clear on `[r8+0x94]`.
    pub site_write: usize,
    /// Absolute address where the null-peer branch joins (`+0x2628513`).
    pub skip_to: usize,
    /// Whether a matched fault may skip the peer update and resume at
    /// `skip_to`.
    pub skip: bool,
    /// Bytes expected at `site_branch` (the peer load, null check, token
    /// gate and both jumps).
    pub expected_branch: &'static [u8],
    /// Bytes expected at `site_read` (the read and compare-exchange loop).
    pub expected_read: &'static [u8],
    /// Bytes expected at `skip_to` (the null-peer join).
    pub expected_skip: &'static [u8],
}

/// Checks the expected bytes at the three sites in `image`, in order
/// (branch, read, skip). Offsets are positions in `image`; out-of-bounds
/// ranges and any differing byte fail closed.
pub fn check_sites(
    image: &[u8],
    site_branch: usize,
    expected_branch: &[u8],
    site_read: usize,
    expected_read: &[u8],
    site_skip: usize,
    expected_skip: &[u8],
) -> Result<(), SiteMismatch> {
    check_named_sites(
        image,
        &[
            ("branch", site_branch, expected_branch),
            ("read", site_read, expected_read),
            ("skip", site_skip, expected_skip),
        ],
    )
}

fn site_range(
    guard: &RecordPeer,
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
/// `guard.base` is the base of the mapped title image of
/// `guard.image_size` bytes.
unsafe fn check_mapped(guard: &RecordPeer) -> Result<(), SiteMismatch> {
    let branch = site_range(guard, "branch", guard.site_branch, guard.expected_branch)?;
    let read = site_range(guard, "read", guard.site_read, guard.expected_read)?;
    let skip = site_range(guard, "skip", guard.skip_to, guard.expected_skip)?;
    let end = branch.end.max(read.end).max(skip.end);
    // SAFETY: as the function contract; `guard.base` is the mapped image of
    // `guard.image_size` bytes and `end <= image_size`.
    let image = unsafe { std::slice::from_raw_parts(guard.base as *const u8, end) };
    check_sites(
        image,
        branch.start,
        guard.expected_branch,
        read.start,
        guard.expected_read,
        skip.start,
        guard.expected_skip,
    )
}

/// Reads four state bytes at `addr` only after confirming they are readable.
fn read_state_bytes(addr: u64) -> Option<[u8; 4]> {
    if addr < MIN_VALID_ADDRESS || !readable_range(addr, 4) {
        return None;
    }
    // SAFETY: `readable_range` confirmed the 4 bytes at `addr` are committed
    // and readable; `read_unaligned` accepts any alignment.
    Some(unsafe { (addr as *const [u8; 4]).read_unaligned() })
}

/// Whether `r8` cannot be a usable peer pointer: below the first page, or
/// the span at `r8+0x91` is not committed and readable.
fn r8_unusable_with(r8: u64, readable: impl FnOnce(u64) -> bool) -> bool {
    if r8 < MIN_VALID_ADDRESS {
        return true;
    }
    match add(r8, PEER_FIRST_AT) {
        Some(at) => !readable(at),
        None => true,
    }
}

fn r8_unusable(r8: u64) -> bool {
    r8_unusable_with(r8, |at| readable_range(at, PEER_SPAN))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TableEntry {
    index: u64,
    ptr: Option<u64>,
    info: Option<u64>,
    prev: Option<u64>,
    next: Option<u64>,
}

/// One job-table entry named by `token` (`rdi`), with its pointer at `+0`
/// and the neighboring entries' pointers. `None` when `token` is not the
/// token (`entry+0x10`) of an aligned entry inside the table.
fn table_entry(token: u64, base: u64, read: impl Fn(u64) -> Option<u64>) -> Option<TableEntry> {
    let begin = base.checked_add(u64::try_from(TABLE_BEGIN_AT).ok()?)?;
    let end = base.checked_add(u64::try_from(TABLE_END_AT).ok()?)?;
    let entry = token.checked_sub(u64::try_from(TABLE_TOKEN_AT).ok()?)?;
    if entry < begin || entry >= end {
        return None;
    }
    let relative = entry - begin;
    if relative % u64::try_from(TABLE_ENTRY).ok()? != 0 {
        return None;
    }
    let index = relative / u64::try_from(TABLE_ENTRY).ok()?;
    let next_at = entry.checked_add(u64::try_from(TABLE_ENTRY).ok()?)?;
    let prev = (index > 0)
        .then(|| entry.checked_sub(u64::try_from(TABLE_ENTRY).ok()?))
        .flatten()
        .and_then(&read);
    let next = next_at
        .checked_add(u64::try_from(TABLE_ENTRY).ok()?)
        .filter(|&after| after <= end)
        .and_then(|_| read(next_at));
    Some(TableEntry {
        index,
        ptr: read(entry),
        info: entry.checked_add(8).and_then(&read),
        prev,
        next,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Record {
    vtable: Option<u64>,
    peer: Option<u64>,
    id: Option<u32>,
    state90: Option<u64>,
    state94: Option<[u8; 4]>,
    field20: Option<u64>,
    field28: Option<u64>,
    token0: Option<u64>,
    token1: Option<u64>,
    table: Option<TableEntry>,
}

#[derive(Debug, Clone, Copy)]
struct Fault {
    site: &'static str,
    rip: usize,
    tid: u32,
    rsi: u64,
    rdi: u64,
    r8: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    site: &'static str,
    rip: usize,
    tid: u32,
    rsi: u64,
    rdi: u64,
    r8: u64,
    popcount: u32,
    record: Record,
}

fn snapshot(fault: Fault, base: u64) -> Snapshot {
    let rsi = fault.rsi;
    let record = Record {
        vtable: add(rsi, RECORD_VTABLE_AT).and_then(read_qword),
        peer: add(rsi, RECORD_PEER_AT).and_then(read_qword),
        id: add(rsi, RECORD_ID_AT).and_then(read_u32),
        state90: add(rsi, RECORD_STATE_AT).and_then(read_qword),
        state94: add(rsi, RECORD_STATE_BYTES_AT).and_then(read_state_bytes),
        field20: add(rsi, RECORD_FIELD20_AT).and_then(read_qword),
        field28: add(rsi, RECORD_FIELD28_AT).and_then(read_qword),
        token0: add(fault.rdi, TOKEN0_AT).and_then(read_qword),
        token1: add(fault.rdi, TOKEN1_AT).and_then(read_qword),
        table: table_entry(fault.rdi, base, read_qword),
    };
    Snapshot {
        site: fault.site,
        rip: fault.rip,
        tid: fault.tid,
        rsi,
        rdi: fault.rdi,
        r8: fault.r8,
        popcount: fault.r8.count_ones(),
        record,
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

/// The four state bytes as hex, or "unreadable".
struct DescribeState(Option<[u8; 4]>);

impl fmt::Display for DescribeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(b) => write!(f, "{:02x} {:02x} {:02x} {:02x}", b[0], b[1], b[2], b[3]),
            None => f.write_str("unreadable"),
        }
    }
}

/// One snapshot as the handler's log line prints it. `fmt::Display` formats
/// into the deferred log's stack buffer, so the handler allocates nothing.
struct Describe<'a>(&'a Snapshot);

impl fmt::Display for Describe<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.0;
        let r = &s.record;
        write!(
            f,
            "site={} rip={:#x} tid={:#x} rsi={:#x} vtable={} r8={:#x} popcount={} peer={} id={} q90={} state94=[{}] field20={} field28={} rdi={:#x} token0={} token1={} table=[",
            s.site,
            s.rip,
            s.tid,
            s.rsi,
            DescribeHex(r.vtable),
            s.r8,
            s.popcount,
            DescribeHex(r.peer),
            DescribeU32(r.id),
            DescribeHex(r.state90),
            DescribeState(r.state94),
            DescribeHex(r.field20),
            DescribeHex(r.field28),
            s.rdi,
            DescribeHex(r.token0),
            DescribeHex(r.token1),
        )?;
        match r.table {
            Some(t) => write!(
                f,
                "entry={} entry_ptr={} entry_info={} prev_ptr={} next_ptr={}",
                t.index,
                DescribeHex(t.ptr),
                DescribeHex(t.info),
                DescribeHex(t.prev),
                DescribeHex(t.next),
            )?,
            None => f.write_str("none")?,
        }
        f.write_str("]")
    }
}

fn site_name(guard: &RecordPeer, rip: usize) -> Option<&'static str> {
    if rip == guard.site_read {
        Some("read")
    } else if rip == guard.site_lock {
        Some("lock")
    } else if rip == guard.site_write {
        Some("and")
    } else {
        None
    }
}

fn snapshot_of(guard: &RecordPeer, rip: usize, context: &CONTEXT) -> Snapshot {
    let site = site_name(guard, rip).unwrap_or("unknown");
    // SAFETY: `GetCurrentThreadId` takes no arguments and returns this
    // thread's id.
    let tid = unsafe { GetCurrentThreadId() };
    snapshot(
        Fault {
            site,
            rip,
            tid,
            rsi: context.Rsi,
            rdi: context.Rdi,
            r8: context.R8,
        },
        guard.base as u64,
    )
}

/// What the handler does with one exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Not ours: pass it on with no diagnostic.
    Pass,
    /// Ours, diagnostic only: log and pass it on.
    Report,
    /// Ours, skipping asked for and within the cap: resume at the null-peer join.
    Skip,
    /// Ours, but the process used its skips: log once and pass it on.
    CapReached,
}

fn step(
    code: NTSTATUS,
    rip: usize,
    r8: u64,
    guard: &RecordPeer,
    skipped: u32,
    r8_unusable: impl FnOnce(u64) -> bool,
) -> Step {
    if code != EXCEPTION_ACCESS_VIOLATION {
        return Step::Pass;
    }
    if site_name(guard, rip).is_none() {
        return Step::Pass;
    }
    if !r8_unusable(r8) {
        return Step::Pass;
    }
    if !guard.skip {
        return Step::Report;
    }
    if skipped >= SKIP_CAP {
        return Step::CapReached;
    }
    Step::Skip
}

/// The guard the handler acts for: set before the handler is registered (so
/// the handler never sees half an install), and taken back when the
/// registration fails, so that a later install can try again. Null: none.
static GUARD: AtomicPtr<RecordPeer> = AtomicPtr::new(null_mut());
/// Skips made since process start, capped at [`SKIP_CAP`].
static SKIPPED: AtomicU32 = AtomicU32::new(0);
/// Whether the cap-reached line has been logged.
static CAP_SAID: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its sites.
    unsafe { handle(info) }
}

/// The handler's work: recognize the fault, snapshot the record and token,
/// and (when asked and still under the cap) resume at the null-peer join.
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
    if site_name(guard, rip).is_none() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    loop {
        let skipped = SKIPPED.load(Ordering::Relaxed);
        match step(record.ExceptionCode, rip, context.R8, guard, skipped, r8_unusable) {
            Step::Pass => return EXCEPTION_CONTINUE_SEARCH,
            Step::Report => {
                let snapshot = snapshot_of(guard, rip, context);
                larp_core::deferred_log::log(format_args!(
                    "record peer: corrupt record peer at title+{:#x}, fault goes on: {}",
                    rip.wrapping_sub(guard.base),
                    Describe(&snapshot)
                ));
                return EXCEPTION_CONTINUE_SEARCH;
            }
            Step::Skip => {
                if SKIPPED
                    .compare_exchange_weak(skipped, skipped.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    let snapshot = snapshot_of(guard, rip, context);
                    larp_core::deferred_log::log(format_args!(
                        "record peer: skipped corrupt record peer {} of {} at title+{:#x}: {}",
                        skipped.saturating_add(1),
                        SKIP_CAP,
                        rip.wrapping_sub(guard.base),
                        Describe(&snapshot)
                    ));
                    context.Rip = guard.skip_to as u64;
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
            Step::CapReached => {
                if !CAP_SAID.swap(true, Ordering::Relaxed) {
                    let snapshot = snapshot_of(guard, rip, context);
                    larp_core::deferred_log::log(format_args!(
                        "record peer: skip cap of {} reached at title+{:#x}, fault goes on: {}",
                        SKIP_CAP,
                        rip.wrapping_sub(guard.base),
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

/// Puts the handler in, once, after checking the image's bytes at all three
/// sites.
///
/// # Safety
/// `guard` is for the mapped image at `guard.base` of `guard.image_size`
/// bytes: the sites are readable there for as long as a handler is
/// registered, and `guard.skip_to` is the null-peer join for that image.
pub unsafe fn install(guard: RecordPeer) -> Install {
    // SAFETY: as the function contract; `check_mapped` bounds its reads by
    // `guard.image_size`.
    if let Err(mismatch) = unsafe { check_mapped(&guard) } {
        return Install::ImageMismatch(mismatch);
    }
    install_with(guard, |handler| {
        // Ahead of the crash report's handler, which reports this fault as a
        // first-chance exception; every non-matching exception goes on to the search.
        // SAFETY: the handler reads validated memory and changes the context
        // only for its three sites with an unusable `r8`.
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
    guard: RecordPeer,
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
    use std::cell::Cell;
    use windows_sys::Win32::Foundation::EXCEPTION_BREAKPOINT;
    use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, EXCEPTION_RECORD};

    const BASE: usize = 0x7FF8_B000_0000;
    const BRANCH: usize = 0x262_84AC;
    const READ: usize = 0x262_84D5;
    const LOCK: usize = 0x262_84E2;
    const WRITE: usize = 0x262_850A;
    const SKIP: usize = 0x262_8513;
    const BRANCH_BYTES: &[u8] = &[
        0x4C, 0x8B, 0x86, 0x80, 0x00, 0x00, 0x00, 0x4D, 0x85, 0xC0, 0x74, 0x5B, 0x48, 0xB8, 0x00, 0x00, 0x00, 0x00,
        0x1E, 0x00, 0x00, 0x00, 0x48, 0x23, 0x47, 0x08, 0x48, 0xB9, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x00, 0x00, 0x00,
        0x48, 0x39, 0xC8, 0x74, 0x3E,
    ];
    const READ_BYTES: &[u8] = &[
        0x41, 0x8A, 0x88, 0x91, 0x00, 0x00, 0x00, 0x38, 0xD1, 0x73, 0x11, 0x89, 0xC8, 0xF0, 0x41, 0x0F, 0xB0, 0x90,
        0x91, 0x00, 0x00, 0x00, 0x38, 0xC1, 0x89, 0xC1, 0x75, 0xEB,
    ];
    const SKIP_BYTES: &[u8] = &[
        0x8A, 0x86, 0x94, 0x00, 0x00, 0x00, 0x45, 0x84, 0xDB, 0x74, 0x08, 0x24, 0x7F, 0x88,
    ];
    const BRANCH_AT: usize = 0x10;
    const READ_AT: usize = 0x40;
    const SKIP_AT: usize = 0x60;
    const IMAGE_LEN: usize = 0x80;

    /// The lock the tests of the process-wide `GUARD` share: Rust runs tests
    /// in parallel threads. Resetting the global leaks the guard rather than
    /// freeing it, so a handler an earlier test registered cannot read a freed box.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        let guard = TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        GUARD.store(null_mut(), Ordering::Release);
        SKIPPED.store(0, Ordering::Relaxed);
        CAP_SAID.store(false, Ordering::Relaxed);
        guard
    }

    fn guard(skip: bool) -> RecordPeer {
        RecordPeer {
            base: BASE,
            image_size: 0x2A0_0000,
            site_branch: BASE + BRANCH,
            site_read: BASE + READ,
            site_lock: BASE + LOCK,
            site_write: BASE + WRITE,
            skip_to: BASE + SKIP,
            skip,
            expected_branch: BRANCH_BYTES,
            expected_read: READ_BYTES,
            expected_skip: SKIP_BYTES,
        }
    }

    fn synthetic_image() -> Vec<u8> {
        let mut image = vec![0u8; IMAGE_LEN];
        image[BRANCH_AT..BRANCH_AT + BRANCH_BYTES.len()].copy_from_slice(BRANCH_BYTES);
        image[READ_AT..READ_AT + READ_BYTES.len()].copy_from_slice(READ_BYTES);
        image[SKIP_AT..SKIP_AT + SKIP_BYTES.len()].copy_from_slice(SKIP_BYTES);
        image
    }

    /// The guard pointed at the live synthetic image, used for `check_mapped`.
    fn mapped_guard(image: &[u8]) -> RecordPeer {
        let base = image.as_ptr() as usize;
        RecordPeer {
            base,
            image_size: image.len(),
            site_branch: base + BRANCH_AT,
            site_read: base + READ_AT,
            site_lock: base + READ_AT + 0x0D,
            site_write: base + READ_AT + 0x35,
            skip_to: base + SKIP_AT,
            skip: false,
            expected_branch: BRANCH_BYTES,
            expected_read: READ_BYTES,
            expected_skip: SKIP_BYTES,
        }
    }

    #[test]
    fn site_byte_checks_accept_the_expected_bytes_and_reject_any_difference() {
        let image = synthetic_image();
        assert_eq!(
            check_sites(
                &image,
                BRANCH_AT,
                BRANCH_BYTES,
                READ_AT,
                READ_BYTES,
                SKIP_AT,
                SKIP_BYTES
            ),
            Ok(())
        );
        for (name, at, bytes) in [
            ("branch", BRANCH_AT, BRANCH_BYTES),
            ("read", READ_AT, READ_BYTES),
            ("skip", SKIP_AT, SKIP_BYTES),
        ] {
            for i in 0..bytes.len() {
                let mut changed = image.clone();
                changed[at + i] ^= 0x01;
                assert_eq!(
                    check_sites(
                        &changed,
                        BRANCH_AT,
                        BRANCH_BYTES,
                        READ_AT,
                        READ_BYTES,
                        SKIP_AT,
                        SKIP_BYTES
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
            check_sites(&image, 0x60, BRANCH_BYTES, READ_AT, READ_BYTES, SKIP_AT, SKIP_BYTES),
            Err(SiteMismatch::OutOfBounds {
                site: "branch",
                offset: 0x60,
                need: BRANCH_BYTES.len(),
                have: IMAGE_LEN,
            })
        );
        assert_eq!(
            check_sites(&image, BRANCH_AT, BRANCH_BYTES, 0x70, READ_BYTES, SKIP_AT, SKIP_BYTES),
            Err(SiteMismatch::OutOfBounds {
                site: "read",
                offset: 0x70,
                need: READ_BYTES.len(),
                have: IMAGE_LEN,
            })
        );
        assert_eq!(
            check_sites(&image, BRANCH_AT, BRANCH_BYTES, READ_AT, READ_BYTES, 0x78, SKIP_BYTES),
            Err(SiteMismatch::OutOfBounds {
                site: "skip",
                offset: 0x78,
                need: SKIP_BYTES.len(),
                have: IMAGE_LEN,
            })
        );
        assert!(matches!(
            check_sites(&image, usize::MAX, BRANCH_BYTES, READ_AT, READ_BYTES, SKIP_AT, SKIP_BYTES),
            Err(SiteMismatch::OutOfBounds { site: "branch", .. })
        ));
    }

    #[test]
    fn mapped_check_reads_the_expected_bytes_and_fails_closed() {
        let image = synthetic_image();
        let valid = mapped_guard(&image);
        // SAFETY: `valid` names the live synthetic image of its size.
        assert_eq!(unsafe { check_mapped(&valid) }, Ok(()));

        let mut changed = image.clone();
        changed[BRANCH_AT + 13] ^= 0x80;
        // SAFETY: names the live changed image of the same size.
        assert_eq!(
            unsafe { check_mapped(&mapped_guard(&changed)) },
            Err(SiteMismatch::Byte {
                site: "branch",
                offset: BRANCH_AT + 13,
                expected: 0xB8,
                found: 0x38,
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
                site: "branch",
                address: base + BRANCH_AT,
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

    #[test]
    fn r8_unusable_refuses_low_addresses_without_probing_and_checks_the_span() {
        let probed = Cell::new(false);
        assert!(r8_unusable_with(0, |_| {
            probed.set(true);
            true
        }));
        assert!(r8_unusable_with(0xFFFF, |_| {
            probed.set(true);
            true
        }));
        assert!(!probed.get(), "a low r8 is refused before a probe");
        assert!(r8_unusable_with(0x1_0000, |at| {
            assert_eq!(at, 0x1_0091);
            false
        }));
        assert!(!r8_unusable_with(0x1_0000, |at| {
            assert_eq!(at, 0x1_0091);
            true
        }));
        assert!(r8_unusable_with(u64::MAX, |_| true), "an overflowing span is unusable");

        let words = [0u64; 64];
        let live = words.as_ptr() as u64;
        assert!(readable_range(live + PEER_FIRST_AT as u64, PEER_SPAN));
        assert!(!r8_unusable(live));
        assert!(!readable_range(0x10, 8));
        assert!(r8_unusable(0x10));
        assert!(r8_unusable(0));
    }

    #[test]
    fn step_matches_only_an_access_violation_at_a_site_with_unusable_r8() {
        let diag = guard(false);
        let skip = guard(true);
        let bad = |value: u64| value == 0x8000;
        let at_read = BASE + READ;
        let at_lock = BASE + LOCK;
        let at_write = BASE + WRITE;
        // Exception code and RIP must both match.
        assert_eq!(step(EXCEPTION_BREAKPOINT, at_read, 0x8000, &skip, 0, bad), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, BASE + READ - 4, 0x8000, &skip, 0, bad), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, BASE + LOCK + 1, 0x8000, &skip, 0, bad), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, BASE + WRITE + 4, 0x8000, &skip, 0, bad), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, BASE, 0x8000, &diag, 0, bad), Step::Pass);
        // r8 must be unusable.
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, at_read, 0x10000, &skip, 0, bad), Step::Pass);
        for site in [at_read, at_lock, at_write] {
            // Diagnostic mode never skips, whatever the count.
            assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, site, 0x8000, &diag, 0, bad), Step::Report);
            assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, site, 0x8000, &diag, SKIP_CAP, bad), Step::Report);
            // Skip mode skips below the cap and reports at it.
            assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, site, 0x8000, &skip, 0, bad), Step::Skip);
            assert_eq!(
                step(EXCEPTION_ACCESS_VIOLATION, site, 0x8000, &skip, SKIP_CAP - 1, bad),
                Step::Skip
            );
            assert_eq!(
                step(EXCEPTION_ACCESS_VIOLATION, site, 0x8000, &skip, SKIP_CAP, bad),
                Step::CapReached
            );
            assert_eq!(
                step(EXCEPTION_ACCESS_VIOLATION, site, 0x8000, &skip, SKIP_CAP + 1, bad),
                Step::CapReached
            );
        }
    }

    fn write_at(bytes: &mut [u8], offset: usize, value: u64) {
        bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn snapshot_reads_record_and_token_fields_without_faulting() {
        let mut record = vec![0u8; 0x130];
        write_at(&mut record, RECORD_VTABLE_AT, 0x7FF8_156E_74D0);
        write_at(&mut record, RECORD_FIELD20_AT, 0x1122_3344_5566_7788);
        write_at(&mut record, RECORD_FIELD28_AT, 0x99AA_BBCC_DDEE_FF00);
        write_at(&mut record, RECORD_PEER_AT, 0x8000);
        write_at(&mut record, RECORD_ID_AT, 0x7D2);
        write_at(&mut record, RECORD_STATE_AT, 0x0435_4920_FFFF_00FF);
        let token = [0x4200_0000_0FFu64, 0x221B_8000_0002u64];
        let rsi = record.as_ptr() as u64;
        let rdi = token.as_ptr() as u64;
        let snap = snapshot(
            Fault {
                site: "read",
                rip: BASE + READ,
                tid: 0xA78,
                rsi,
                rdi,
                r8: 0x8000,
            },
            BASE as u64,
        );
        let r = snap.record;
        assert_eq!(snap.site, "read");
        assert_eq!(snap.tid, 0xA78);
        assert_eq!(snap.popcount, 1);
        assert_eq!(r.vtable, Some(0x7FF8_156E_74D0));
        assert_eq!(r.peer, Some(0x8000));
        assert_eq!(r.id, Some(0x7D2));
        assert_eq!(r.state90, Some(0x0435_4920_FFFF_00FF));
        assert_eq!(r.state94, Some([0x20, 0x49, 0x35, 0x04]));
        assert_eq!(r.field20, Some(0x1122_3344_5566_7788));
        assert_eq!(r.field28, Some(0x99AA_BBCC_DDEE_FF00));
        assert_eq!(r.token0, Some(0x4200_0000_0FF));
        assert_eq!(r.token1, Some(0x221B_8000_0002));
        assert_eq!(r.table, None, "the token is not in the title's job table");

        let line = Describe(&snap).to_string();
        for part in [
            "site=read",
            "tid=0xa78",
            "vtable=0x7ff8156e74d0",
            "r8=0x8000",
            "popcount=1",
            "peer=0x8000",
            "id=0x7d2",
            "q90=0x4354920ffff00ff",
            "state94=[20 49 35 04]",
            "field20=0x1122334455667788",
            "field28=0x99aabbccddeeff00",
            "token0=0x420000000ff",
            "token1=0x221b80000002",
            "table=[none]",
        ] {
            assert!(line.contains(part), "missing {part:?} in {line}");
        }
        assert!(line.contains(&format!("rsi={rsi:#x}")), "{line}");
        assert!(line.contains(&format!("rdi={rdi:#x}")), "{line}");
        assert!(line.contains(&format!("rip={:#x}", BASE + READ)), "{line}");
    }

    #[test]
    fn popcount_names_the_observed_single_bit_peer_values() {
        let fault = |r8| Fault {
            site: "read",
            rip: BASE + READ,
            tid: 1,
            rsi: 0x10,
            rdi: 0x20,
            r8,
        };
        for value in [0x8000u64, 0x8000_0000, 0x8_0000_0000] {
            assert_eq!(snapshot(fault(value), BASE as u64).popcount, 1, "{value:#x}");
        }
        assert_eq!(snapshot(fault(0x8001), BASE as u64).popcount, 2);
        assert_eq!(snapshot(fault(0), BASE as u64).popcount, 0);
    }

    #[test]
    fn table_entry_finds_index_and_neighbors_and_skips_misaligned_or_out_of_range() {
        let base = BASE as u64;
        let begin = base + TABLE_BEGIN_AT as u64;
        let end = base + TABLE_END_AT as u64;
        let entry = begin + 1206 * TABLE_ENTRY as u64;
        assert_eq!(entry, base + 0x943_2ED0, "entry[1206] of the report");
        let token = entry + TABLE_TOKEN_AT as u64;
        let read = |addr: u64| match addr {
            a if a == entry => Some(0xE65_BB58C0),
            a if a == entry + 8 => Some(0x7_0000_144A_D98C5),
            a if a == entry - TABLE_ENTRY as u64 => Some(0xAAAA),
            a if a == entry + TABLE_ENTRY as u64 => Some(0xBBBB),
            _ => None,
        };
        assert_eq!(
            table_entry(token, base, read),
            Some(TableEntry {
                index: 1206,
                ptr: Some(0xE65_BB58C0),
                info: Some(0x7_0000_144A_D98C5),
                prev: Some(0xAAAA),
                next: Some(0xBBBB),
            })
        );

        // The first entry has no previous pointer read; the last has no next.
        let first = begin + TABLE_TOKEN_AT as u64;
        let reads = Cell::new(0);
        let first_read = |addr: u64| {
            reads.set(reads.get() + 1);
            assert!(addr != begin - TABLE_ENTRY as u64, "the entry before the first is not read");
            match addr {
                a if a == begin => Some(0x1111),
                a if a == begin + 8 => Some(0x2222),
                a if a == begin + TABLE_ENTRY as u64 => Some(0x3333),
                _ => None,
            }
        };
        let got = table_entry(first, base, first_read).expect("the first entry");
        assert_eq!(got.index, 0);
        assert_eq!(got.ptr, Some(0x1111));
        assert_eq!(got.info, Some(0x2222));
        assert_eq!(got.prev, None);
        assert_eq!(got.next, Some(0x3333));
        assert_eq!(reads.get(), 3, "only this entry, its info and the next pointer");

        let last = end - TABLE_TOKEN_AT as u64;
        let last_entry = end - TABLE_ENTRY as u64;
        let last_read = |addr: u64| match addr {
            a if a == last_entry => Some(0x4444),
            a if a == last_entry + 8 => Some(0x5555),
            a if a == last_entry - TABLE_ENTRY as u64 => Some(0x6666),
            _ => panic!("read outside the table at {addr:#x}"),
        };
        let got = table_entry(last, base, last_read).expect("the last entry");
        assert_eq!(got.index, 2039);
        assert_eq!(got.prev, Some(0x6666));
        assert_eq!(got.next, None);

        // Misaligned tokens and tokens outside the table are refused.
        assert_eq!(table_entry(token + 8, base, read), None);
        assert_eq!(table_entry(begin, base, read), None);
        assert_eq!(table_entry(end + TABLE_TOKEN_AT as u64, base, read), None);
        assert_eq!(table_entry(0, base, read), None);
    }

    #[test]
    fn snapshot_marks_unreadable_record_and_token_fields() {
        let snap = snapshot(
            Fault {
                site: "write",
                rip: BASE + WRITE,
                tid: 7,
                rsi: 0x10,
                rdi: 0x20,
                r8: 0x8000_0000,
            },
            BASE as u64,
        );
        let r = snap.record;
        assert_eq!(r.vtable, None);
        assert_eq!(r.peer, None);
        assert_eq!(r.id, None);
        assert_eq!(r.state90, None);
        assert_eq!(r.state94, None);
        assert_eq!(r.field20, None);
        assert_eq!(r.field28, None);
        assert_eq!(r.token0, None);
        assert_eq!(r.token1, None);
        assert_eq!(r.table, None);
        assert_eq!(snap.popcount, 1);
        let line = Describe(&snap).to_string();
        for part in [
            "site=write",
            "vtable=unreadable",
            "peer=unreadable",
            "id=unreadable",
            "q90=unreadable",
            "state94=[unreadable]",
            "field20=unreadable",
            "field28=unreadable",
            "token0=unreadable",
            "token1=unreadable",
            "table=[none]",
        ] {
            assert!(line.contains(part), "missing {part:?} in {line}");
        }

        // A live record whose token is not in the table leaves the table empty.
        let record = [0u64; 0x130 / 8];
        let token = [0u64; 2];
        let snap = snapshot(
            Fault {
                site: "lock",
                rip: BASE + LOCK,
                tid: 8,
                rsi: record.as_ptr() as u64,
                rdi: token.as_ptr() as u64,
                r8: 0x8000,
            },
            BASE as u64,
        );
        assert_eq!(snap.record.vtable, Some(0));
        assert_eq!(snap.record.peer, Some(0));
        assert_eq!(snap.record.table, None);
        assert!(Describe(&snap).to_string().contains("site=lock"));
    }

    /// `on_fault` with a fabricated access violation: what it returns and
    /// the `rip` it leaves.
    fn fault_with(site: usize, code: NTSTATUS, r8: u64) -> (i32, u64) {
        // SAFETY: zero is a valid value for every field used.
        let (mut record, mut context): (EXCEPTION_RECORD, CONTEXT) =
            unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
        record.ExceptionCode = code;
        record.ExceptionAddress = site as *mut c_void;
        context.Rip = site as u64;
        context.Rsi = 0x10;
        context.Rdi = 0x20;
        context.R8 = r8;
        let mut info = EXCEPTION_POINTERS {
            ExceptionRecord: &mut record,
            ContextRecord: &mut context,
        };
        // SAFETY: the record and context live across the call.
        let action = unsafe { on_fault(&mut info) };
        (action, context.Rip)
    }

    #[test]
    fn installed_handler_catches_only_its_sites_with_unusable_r8_and_passes_on() {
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

        let at_read = BASE + READ;
        let at_lock = BASE + LOCK;
        let at_write = BASE + WRITE;
        for (code, site, r8) in [
            (EXCEPTION_BREAKPOINT, at_read, 0x10u64),
            (EXCEPTION_ACCESS_VIOLATION, BASE + READ - 4, 0x10),
            (EXCEPTION_ACCESS_VIOLATION, BASE + LOCK + 1, 0x10),
            (EXCEPTION_ACCESS_VIOLATION, BASE + 0x1000, 0x8000_0000_000),
        ] {
            assert_eq!(
                fault_with(site, code, r8),
                (EXCEPTION_CONTINUE_SEARCH, site as u64),
                "not ours: {code:#x} at {site:#x}"
            );
        }
        let readable = [0u64; 64];
        let good = readable.as_ptr() as u64;
        assert!(!r8_unusable(good));
        for site in [at_read, at_lock, at_write] {
            assert_eq!(
                fault_with(site, EXCEPTION_ACCESS_VIOLATION, good),
                (EXCEPTION_CONTINUE_SEARCH, site as u64),
                "a readable r8 is not this fault"
            );
        }
        // Ours, diagnostic only: the fault goes on to the crash handler unchanged.
        for site in [at_read, at_lock, at_write] {
            assert_eq!(
                fault_with(site, EXCEPTION_ACCESS_VIOLATION, 0x8000),
                (EXCEPTION_CONTINUE_SEARCH, site as u64)
            );
        }
        assert_eq!(SKIPPED.load(Ordering::Relaxed), 0, "diagnostic mode skips nothing");
    }

    #[test]
    fn skip_mode_resumes_at_the_null_peer_join_up_to_the_cap_then_passes_on() {
        let _serial = serial();
        assert_eq!(
            install_with(guard(true), |_| std::ptr::dangling_mut::<c_void>()),
            Install::Done
        );
        let sites = [BASE + READ, BASE + LOCK, BASE + WRITE];
        for n in 0..SKIP_CAP {
            let site = sites[n as usize % sites.len()];
            assert_eq!(
                fault_with(site, EXCEPTION_ACCESS_VIOLATION, 0x8000),
                (EXCEPTION_CONTINUE_EXECUTION, (BASE + SKIP) as u64),
                "skip {n}"
            );
            assert_eq!(SKIPPED.load(Ordering::Relaxed), n + 1);
        }
        assert_eq!(
            fault_with(BASE + WRITE, EXCEPTION_ACCESS_VIOLATION, 0x8000),
            (EXCEPTION_CONTINUE_SEARCH, (BASE + WRITE) as u64),
            "past the cap the fault goes on with its own rip"
        );
        assert_eq!(SKIPPED.load(Ordering::Relaxed), SKIP_CAP);
        assert!(CAP_SAID.load(Ordering::Relaxed), "the cap is reported once");
        assert_eq!(
            fault_with(BASE + READ, EXCEPTION_ACCESS_VIOLATION, 0x8000),
            (EXCEPTION_CONTINUE_SEARCH, (BASE + READ) as u64)
        );
        assert_eq!(SKIPPED.load(Ordering::Relaxed), SKIP_CAP);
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
                        assert_eq!(
                            handler.map(|h| h as *const c_void),
                            Some(on_fault as *const c_void)
                        );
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
