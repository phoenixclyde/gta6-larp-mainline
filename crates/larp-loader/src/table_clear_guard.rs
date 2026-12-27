//! The title's world table clear, diagnosed (and optionally skipped past) on
//! a corrupt bucket (issue #2568).
//!
//! The world object `W` holds a bucket table at `W+0xf0010`: a pointer `T` to
//! the bucket array (`+0`), a `u32` bucket count (`+8`, 52021 in the observed
//! runs), a `u32` in-use count (`+0x10`), a chain head (`+0x28`), and nodes
//! linked through their first qword with the next node at `+0x20`. The
//! title's clear walks every bucket (`+0x55ae100`): it reads the bucket head
//! (`mov r10, [r11 + r9*8]`) and then dereferences it (`mov rsi,
//! [r10+0x20]` at `+0x55ae14c`, `mov [r10], r11` at `+0x55ae150`). Five
//! observed crashes read an access violation at those two instructions with
//! `r10` a power of two (`0x8000`, `2^25`, `2^28`, `2^35`) or other non-pointer
//! bytes, while the table header and bucket array stayed committed: a bucket
//! slot was overwritten with foreign data, and who wrote it is unknown.
//!
//! This module adds an independent vectored exception handler that recognizes
//! only an access violation at those two sites whose `r10` is below the first
//! page or not readable (by `VirtualQuery`), snapshots the table header,
//! in-use count, chain head and the neighboring bucket slots safely, and logs
//! one structured line. By default the fault then goes on to the search as it
//! would (`EXCEPTION_CONTINUE_SEARCH`), leaving the existing crash report in
//! place. When `LARP_TABLE_CLEAR_GUARD=1` asked for skipping, up to
//! [`SKIP_CAP`] matched faults per process resume at the clear's loop tail
//! (`+0x55ae165`: reload the bucket array and clear the bad slot, then
//! advance), turning that crash into a log line and a run that continues.
//! Skipping masks the symptom and is capped so a widely damaged table still
//! ends the process. The handler acts only where the image's bytes at both
//! sites match the table byte for byte.

use std::ffi::c_void;
use std::fmt;
use std::mem::MaybeUninit;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    PVECTORED_EXCEPTION_HANDLER,
};
use windows_sys::Win32::System::Memory::{
    MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD,
    PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery,
};

/// Offset in the world object `W` of the bucket table pointer `T`.
const TABLE_POINTER_AT: usize = 0xF0010;
/// Offsets in the table `T`.
const BUCKET_ARRAY_AT: usize = 0x0;
const BUCKET_COUNT_AT: usize = 0x8;
const IN_USE_AT: usize = 0x10;
const HEAD_AT: usize = 0x28;
/// The title's code writes `[r10]` and reads `[r10+0x20]`; a node pointer
/// must cover both.
const NODE_SPAN: usize = 0x28;
/// Addresses below this are never a mapped title pointer (the first 64 KiB
/// stay unallocated on Windows).
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// Most bucket skips one process makes when skipping was asked for.
pub const SKIP_CAP: u32 = 4;
/// Bucket offsets logged around `r9`.
const NEIGHBOR_DELTAS: [i32; 8] = [-4, -3, -2, -1, 1, 2, 3, 4];
const NEIGHBOR_COUNT: usize = NEIGHBOR_DELTAS.len();

/// Where the world table clear faults, its table layout, and how to return
/// from it, as addresses in the mapped image (`larp_game::hooks::WorldTableClear`).
#[derive(Debug, Clone, Copy)]
pub struct TableClear {
    /// Base address of the mapped title image, for offsets in the log.
    pub base: usize,
    /// Size of the mapped title image in bytes, bounding the byte checks.
    pub image_size: usize,
    /// Absolute address of the node read (`mov rsi, [r10+0x20]`).
    pub site_read: usize,
    /// Absolute address of the node write (`mov [r10], r11`).
    pub site_write: usize,
    /// Absolute address of the loop tail that clears the bad bucket slot
    /// and advances to the next bucket (`+0x55ae165`).
    pub skip_to: usize,
    /// Whether a matched fault may skip the bad bucket and resume at
    /// `skip_to`.
    pub skip: bool,
    /// Bytes expected at `site_read` before the handler is registered.
    pub expected_read: &'static [u8],
    /// Bytes expected at `site_write`.
    pub expected_write: &'static [u8],
}

/// Why the image's bytes did not match the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SiteMismatch {
    /// The site's address lies below the image base.
    BeforeImage { site: &'static str, address: usize },
    /// The expected bytes run past the end of the image.
    OutOfBounds { site: &'static str, offset: usize, need: usize, have: usize },
    /// A byte differs from the expected one.
    Byte { site: &'static str, offset: usize, expected: u8, found: u8 },
}

impl std::fmt::Display for SiteMismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BeforeImage { site, address } => {
                write!(f, "{site} site at {address:#x} lies below the image base")
            }
            Self::OutOfBounds { site, offset, need, have } => {
                write!(f, "{site} site +{offset:#x} needs {need} bytes, image has {have}")
            }
            Self::Byte { site, offset, expected, found } => {
                write!(f, "{site} site +{offset:#x}: expected byte {expected:#04x}, found byte {found:#04x}")
            }
        }
    }
}

/// Checks the expected bytes at named sites in `image`, in order. Offsets
/// are positions in `image`; out-of-bounds ranges and any differing byte
/// fail closed.
pub(crate) fn check_named_sites(
    image: &[u8],
    sites: &[(&'static str, usize, &[u8])],
) -> Result<(), SiteMismatch> {
    for &(site, offset, expected) in sites {
        let Some(end) = offset.checked_add(expected.len()) else {
            return Err(SiteMismatch::OutOfBounds { site, offset, need: expected.len(), have: image.len() });
        };
        if end > image.len() {
            return Err(SiteMismatch::OutOfBounds { site, offset, need: expected.len(), have: image.len() });
        }
        for (i, &expected) in expected.iter().enumerate() {
            let found = image[offset + i];
            if found != expected {
                return Err(SiteMismatch::Byte { site, offset: offset + i, expected, found });
            }
        }
    }
    Ok(())
}

/// Checks the expected bytes at both sites in `image`, in order (read then
/// write). Offsets are positions in `image`; out-of-bounds ranges and any
/// differing byte fail closed.
pub fn check_sites(
    image: &[u8],
    site_read: usize,
    expected_read: &[u8],
    site_write: usize,
    expected_write: &[u8],
) -> Result<(), SiteMismatch> {
    check_named_sites(
        image,
        &[("read", site_read, expected_read), ("write", site_write, expected_write)],
    )
}

/// [`check_sites`] over the mapped image, using `guard.base` and
/// `guard.image_size` as bounds.
///
/// # Safety
/// `guard.base` is the base of the mapped title image of
/// `guard.image_size` bytes.
unsafe fn check_mapped(guard: &TableClear) -> Result<(), SiteMismatch> {
    let read = guard
        .site_read
        .checked_sub(guard.base)
        .ok_or(SiteMismatch::BeforeImage { site: "read", address: guard.site_read })?;
    let write = guard
        .site_write
        .checked_sub(guard.base)
        .ok_or(SiteMismatch::BeforeImage { site: "write", address: guard.site_write })?;
    let read_end = read
        .checked_add(guard.expected_read.len())
        .ok_or(SiteMismatch::OutOfBounds {
            site: "read",
            offset: read,
            need: guard.expected_read.len(),
            have: guard.image_size,
        })?;
    if read_end > guard.image_size {
        return Err(SiteMismatch::OutOfBounds {
            site: "read",
            offset: read,
            need: guard.expected_read.len(),
            have: guard.image_size,
        });
    }
    let write_end = write
        .checked_add(guard.expected_write.len())
        .ok_or(SiteMismatch::OutOfBounds {
            site: "write",
            offset: write,
            need: guard.expected_write.len(),
            have: guard.image_size,
        })?;
    if write_end > guard.image_size {
        return Err(SiteMismatch::OutOfBounds {
            site: "write",
            offset: write,
            need: guard.expected_write.len(),
            have: guard.image_size,
        });
    }
    let end = read_end.max(write_end);
    // SAFETY: as the function contract; `guard.base` is the mapped image of
    // `guard.image_size` bytes and `end <= image_size`.
    let image = unsafe { std::slice::from_raw_parts(guard.base as *const u8, end) };
    check_sites(image, read, guard.expected_read, write, guard.expected_write)
}

/// Whether `[addr, addr + len)` is committed and readable, page by page with
/// `VirtualQuery`, without touching the memory itself.
pub(crate) fn readable_range(addr: u64, len: usize) -> bool {
    let Some(end) = addr.checked_add(len as u64) else {
        return false;
    };
    if addr == 0 || end > usize::MAX as u64 {
        return false;
    }
    let mut at = addr;
    while at < end {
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
            return false;
        }
        // SAFETY: `VirtualQuery` filled the whole structure, checked above.
        let mbi = unsafe { mbi.assume_init() };
        if mbi.State != MEM_COMMIT {
            return false;
        }
        if mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS) != 0 {
            return false;
        }
        let protect = mbi.Protect & 0xFF;
        let readable = protect == PAGE_READONLY
            || protect == PAGE_WRITECOPY
            || protect == PAGE_READWRITE
            || protect == PAGE_EXECUTE_READ
            || protect == PAGE_EXECUTE_WRITECOPY
            || protect == PAGE_EXECUTE_READWRITE;
        if !readable {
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

/// Whether `[addr, addr + len)` is committed and writable, page by page with
/// `VirtualQuery`, without touching the memory itself. A read-only page is
/// rejected: an exception handler must not fault again on its own store.
pub(crate) fn writable_range(addr: u64, len: usize) -> bool {
    let Some(end) = addr.checked_add(len as u64) else {
        return false;
    };
    if addr == 0 || end > usize::MAX as u64 {
        return false;
    }
    let mut at = addr;
    while at < end {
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
            return false;
        }
        // SAFETY: `VirtualQuery` filled the whole structure, checked above.
        let mbi = unsafe { mbi.assume_init() };
        if mbi.State != MEM_COMMIT {
            return false;
        }
        if mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS) != 0 {
            return false;
        }
        let protect = mbi.Protect & 0xFF;
        let writable = protect == PAGE_WRITECOPY
            || protect == PAGE_READWRITE
            || protect == PAGE_EXECUTE_WRITECOPY
            || protect == PAGE_EXECUTE_READWRITE;
        if !writable {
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

pub(crate) fn add(addr: u64, offset: usize) -> Option<u64> {
    addr.checked_add(u64::try_from(offset).ok()?)
}

/// Reads a qword at `addr` only after confirming the range is readable.
pub(crate) fn read_qword(addr: u64) -> Option<u64> {
    if addr < MIN_VALID_ADDRESS || !readable_range(addr, std::mem::size_of::<u64>()) {
        return None;
    }
    // SAFETY: `readable_range` confirmed the 8 bytes at `addr` are committed
    // and readable; `read_unaligned` accepts any alignment.
    Some(unsafe { (addr as *const u64).read_unaligned() })
}

/// Reads a dword at `addr` only after confirming the range is readable.
pub(crate) fn read_u32(addr: u64) -> Option<u32> {
    if addr < MIN_VALID_ADDRESS || !readable_range(addr, std::mem::size_of::<u32>()) {
        return None;
    }
    // SAFETY: `readable_range` confirmed the 4 bytes at `addr` are committed
    // and readable; `read_unaligned` accepts any alignment.
    Some(unsafe { (addr as *const u32).read_unaligned() })
}

/// Whether `r10` cannot be a readable node pointer: below the first page,
/// or the node span is not committed and readable.
fn r10_unusable_with(r10: u64, readable: impl FnOnce(u64) -> bool) -> bool {
    r10 < MIN_VALID_ADDRESS || !readable(r10)
}

fn r10_unusable(r10: u64) -> bool {
    r10_unusable_with(r10, |addr| readable_range(addr, NODE_SPAN))
}

fn power_of_two(value: u64) -> bool {
    value != 0 && value.is_power_of_two()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Table {
    buckets: u64,
    bucket_count: u32,
    in_use: u32,
    head: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Neighbor {
    delta: i32,
    slot: Option<u64>,
    value: Option<u64>,
}

impl Neighbor {
    const EMPTY: Self = Self { delta: 0, slot: None, value: None };
}

#[derive(Debug, Clone, Copy)]
struct Fault {
    site: &'static str,
    rip: usize,
    r9: u64,
    rdx: u64,
    r8: u64,
    r10: u64,
    r11: u64,
    w: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    site: &'static str,
    rip: usize,
    r9: u64,
    rdx: u64,
    r8: u64,
    r10: u64,
    r11: u64,
    w: u64,
    t: Option<u64>,
    table: Option<Table>,
    neighbors: [Neighbor; NEIGHBOR_COUNT],
    power_of_two: bool,
}

fn empty_neighbors() -> [Neighbor; NEIGHBOR_COUNT] {
    let mut out = [Neighbor::EMPTY; NEIGHBOR_COUNT];
    for (neighbor, delta) in out.iter_mut().zip(NEIGHBOR_DELTAS) {
        neighbor.delta = delta;
    }
    out
}

fn neighbors_from(buckets: u64, r9: u64, read: impl Fn(u64) -> Option<u64>) -> [Neighbor; NEIGHBOR_COUNT] {
    let mut out = empty_neighbors();
    for neighbor in &mut out {
        let index = i128::from(r9) + i128::from(neighbor.delta);
        neighbor.slot = u64::try_from(index)
            .ok()
            .and_then(|index| index.checked_mul(8))
            .and_then(|offset| buckets.checked_add(offset));
        neighbor.value = neighbor.slot.and_then(|addr| read(addr));
    }
    out
}

fn snapshot(fault: Fault) -> Snapshot {
    let t = add(fault.w, TABLE_POINTER_AT).and_then(read_qword);
    let table = t.and_then(|t| {
        let buckets = add(t, BUCKET_ARRAY_AT).and_then(read_qword)?;
        let bucket_count = add(t, BUCKET_COUNT_AT).and_then(read_u32)?;
        let in_use = add(t, IN_USE_AT).and_then(read_u32)?;
        let head = add(t, HEAD_AT).and_then(read_qword)?;
        Some(Table { buckets, bucket_count, in_use, head })
    });
    let neighbors = match table {
        Some(table) => neighbors_from(table.buckets, fault.r9, read_qword),
        None => empty_neighbors(),
    };
    Snapshot {
        site: fault.site,
        rip: fault.rip,
        r9: fault.r9,
        rdx: fault.rdx,
        r8: fault.r8,
        r10: fault.r10,
        r11: fault.r11,
        w: fault.w,
        t,
        table,
        neighbors,
        power_of_two: power_of_two(fault.r10),
    }
}

/// The neighboring bucket slots as the log line prints them.
struct DescribeNeighbors<'a>(&'a [Neighbor; NEIGHBOR_COUNT]);

impl fmt::Display for DescribeNeighbors<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, neighbor) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(" ")?;
            }
            let sign = if neighbor.delta < 0 { '-' } else { '+' };
            match neighbor.value {
                Some(value) => write!(f, "r9{sign}{}={value:#x}", neighbor.delta.abs())?,
                None if neighbor.slot.is_some() => {
                    write!(f, "r9{sign}{}=unreadable", neighbor.delta.abs())?
                }
                None => write!(f, "r9{sign}{}=none", neighbor.delta.abs())?,
            }
        }
        Ok(())
    }
}

/// One snapshot as the handler's log line prints it. `fmt::Display` formats
/// into the deferred log's stack buffer, so the handler allocates nothing.
struct Describe<'a>(&'a Snapshot);

impl fmt::Display for Describe<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.0;
        write!(
            f,
            "site={} rip={:#x} r9={:#x} rdx={:#x} r8={:#x} r10={:#x} r11={:#x} W={:#x} T=",
            s.site, s.rip, s.r9, s.rdx, s.r8, s.r10, s.r11, s.w
        )?;
        match s.t {
            Some(t) => write!(f, "{t:#x}")?,
            None => f.write_str("unreadable")?,
        }
        f.write_str(" ")?;
        match s.table {
            Some(t) => write!(
                f,
                "buckets={:#x} bucket_count={:#x} in_use={:#x} head={:#x}",
                t.buckets, t.bucket_count, t.in_use, t.head
            )?,
            None => f.write_str("unreadable")?,
        }
        write!(f, " power_of_two={} neighbors=[", if s.power_of_two { "yes" } else { "no" })?;
        write!(f, "{}", DescribeNeighbors(&s.neighbors))?;
        f.write_str("]")
    }
}

fn snapshot_of(guard: &TableClear, rip: usize, context: &CONTEXT) -> Snapshot {
    let site = if rip == guard.site_read { "read" } else { "write" };
    snapshot(Fault {
        site,
        rip,
        r9: context.R9,
        rdx: context.Rdx,
        r8: context.R8,
        r10: context.R10,
        r11: context.R11,
        w: context.Rcx,
    })
}

/// What the handler does with one exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Not ours: pass it on with no diagnostic.
    Pass,
    /// Ours, diagnostic only: log and pass it on.
    Report,
    /// Ours, skipping asked for and within the cap: resume at the loop tail.
    Skip,
    /// Ours, but the process used its skips: log once and pass it on.
    CapReached,
}

fn step(
    code: NTSTATUS,
    rip: usize,
    r10: u64,
    guard: &TableClear,
    skipped: u32,
    r10_unusable: impl FnOnce(u64) -> bool,
) -> Step {
    if code != EXCEPTION_ACCESS_VIOLATION {
        return Step::Pass;
    }
    if rip != guard.site_read && rip != guard.site_write {
        return Step::Pass;
    }
    if !r10_unusable(r10) {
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
static GUARD: AtomicPtr<TableClear> = AtomicPtr::new(null_mut());
/// Skips made since process start, capped at [`SKIP_CAP`].
static SKIPPED: AtomicU32 = AtomicU32::new(0);
/// Whether the cap-reached line has been logged.
static CAP_SAID: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its sites.
    unsafe { handle(info) }
}

/// The handler's work: recognize the fault, snapshot the table, and (when
/// asked and still under the cap) resume at the clear's loop tail.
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
    if rip != guard.site_read && rip != guard.site_write {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    loop {
        let skipped = SKIPPED.load(Ordering::Relaxed);
        match step(record.ExceptionCode, rip, context.R10, guard, skipped, r10_unusable) {
            Step::Pass => return EXCEPTION_CONTINUE_SEARCH,
            Step::Report => {
                let snapshot = snapshot_of(guard, rip, context);
                larp_core::deferred_log::log(format_args!(
                    "world table clear: corrupt bucket at title+{:#x}, fault goes on: {}",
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
                        "world table clear: skipped corrupt bucket {} of {} at title+{:#x}: {}",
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
                        "world table clear: skip cap of {} reached at title+{:#x}, fault goes on: {}",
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

/// Puts the handler in, once, after checking the image's bytes at both sites.
///
/// # Safety
/// `guard` is for the mapped image at `guard.base` of `guard.image_size`
/// bytes: the sites are readable there for as long as a handler is
/// registered, and `guard.skip_to` is the clear's loop tail for that image.
pub unsafe fn install(guard: TableClear) -> Install {
    // SAFETY: as the function contract; `check_mapped` bounds its reads by
    // `guard.image_size`.
    if let Err(mismatch) = unsafe { check_mapped(&guard) } {
        return Install::ImageMismatch(mismatch);
    }
    install_with(guard, |handler| {
        // Ahead of the crash report's handler, which reports this fault as a
        // first-chance exception; every non-matching exception goes on to the search.
        // SAFETY: the handler reads validated memory and changes the context
        // only for its two sites with an unusable `r10`.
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
    guard: TableClear,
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
    const READ: usize = 0x55A_E14C;
    const WRITE: usize = 0x55A_E150;
    const SKIP: usize = 0x55A_E165;
    const READ_BYTES: &[u8] = &[0x49, 0x8B, 0x72, 0x20, 0x4D, 0x89, 0x1A, 0x4C, 0x89, 0x50, 0x28, 0x4D, 0x89, 0xD3];
    const WRITE_BYTES: &[u8] = &[0x4D, 0x89, 0x1A];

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

    fn guard(skip: bool) -> TableClear {
        TableClear {
            base: BASE,
            image_size: 0x560_0000,
            site_read: BASE + READ,
            site_write: BASE + WRITE,
            skip_to: BASE + SKIP,
            skip,
            expected_read: READ_BYTES,
            expected_write: WRITE_BYTES,
        }
    }

    fn synthetic_image() -> Vec<u8> {
        let mut image = vec![0u8; 0x40];
        image[0x10..0x10 + READ_BYTES.len()].copy_from_slice(READ_BYTES);
        image[0x14..0x14 + WRITE_BYTES.len()].copy_from_slice(WRITE_BYTES);
        image
    }

    #[test]
    fn site_byte_checks_accept_the_expected_bytes_and_reject_any_difference() {
        let image = synthetic_image();
        assert_eq!(check_sites(&image, 0x10, READ_BYTES, 0x14, WRITE_BYTES), Ok(()));
        // Every byte of the read range is checked, both ends included.
        for i in 0..READ_BYTES.len() {
            let mut changed = image.clone();
            changed[0x10 + i] ^= 0x01;
            assert_eq!(
                check_sites(&changed, 0x10, READ_BYTES, 0x14, WRITE_BYTES),
                Err(SiteMismatch::Byte {
                    site: "read",
                    offset: 0x10 + i,
                    expected: READ_BYTES[i],
                    found: READ_BYTES[i] ^ 0x01,
                })
            );
        }
        // The write site is checked on its own once the read's range ends
        // before it (the retail read range covers the write's bytes too).
        let mut changed = image.clone();
        changed[0x14] = 0;
        assert_eq!(
            check_sites(&changed, 0x10, &READ_BYTES[..4], 0x14, WRITE_BYTES),
            Err(SiteMismatch::Byte { site: "write", offset: 0x14, expected: 0x4D, found: 0 })
        );
    }

    #[test]
    fn site_byte_checks_reject_offsets_outside_the_image() {
        let image = synthetic_image();
        assert_eq!(
            check_sites(&image, 0x3C, READ_BYTES, 0x14, WRITE_BYTES),
            Err(SiteMismatch::OutOfBounds { site: "read", offset: 0x3C, need: READ_BYTES.len(), have: 0x40 })
        );
        assert_eq!(
            check_sites(&image, 0x10, READ_BYTES, 0x3E, WRITE_BYTES),
            Err(SiteMismatch::OutOfBounds { site: "write", offset: 0x3E, need: WRITE_BYTES.len(), have: 0x40 })
        );
        assert!(matches!(
            check_sites(&image, usize::MAX, READ_BYTES, 0x14, WRITE_BYTES),
            Err(SiteMismatch::OutOfBounds { site: "read", .. })
        ));
    }

    #[test]
    fn mismatch_text_names_the_site_and_bytes() {
        assert_eq!(
            SiteMismatch::Byte { site: "read", offset: 0x55A_E14C, expected: 0x49, found: 0 }.to_string(),
            "read site +0x55ae14c: expected byte 0x49, found byte 0x00"
        );
        assert_eq!(
            SiteMismatch::BeforeImage { site: "write", address: 0x1000 }.to_string(),
            "write site at 0x1000 lies below the image base"
        );
    }

    #[test]
    fn mapped_check_reads_the_expected_bytes_and_fails_closed() {
        let image = synthetic_image();
        let base = image.as_ptr() as usize;
        let mut valid = guard(false);
        valid.base = base;
        valid.image_size = image.len();
        valid.site_read = base + 0x10;
        valid.site_write = base + 0x14;
        valid.skip_to = base + 0x20;
        // SAFETY: `valid` names the live synthetic image of its size.
        assert_eq!(unsafe { check_mapped(&valid) }, Ok(()));

        let mut changed = image.clone();
        changed[0x10 + 13] ^= 0x80;
        let mut wrong_byte = valid;
        wrong_byte.base = changed.as_ptr() as usize;
        wrong_byte.site_read = changed.as_ptr() as usize + 0x10;
        wrong_byte.site_write = changed.as_ptr() as usize + 0x14;
        wrong_byte.skip_to = changed.as_ptr() as usize + 0x20;
        // SAFETY: names the live changed image of the same size.
        assert_eq!(
            unsafe { check_mapped(&wrong_byte) },
            Err(SiteMismatch::Byte { site: "read", offset: 0x1D, expected: 0xD3, found: 0x53 })
        );

        let mut below = valid;
        below.base = base + 0x20;
        // SAFETY: the base is higher than before, so every offset is below it;
        // no memory is read.
        assert_eq!(
            unsafe { check_mapped(&below) },
            Err(SiteMismatch::BeforeImage { site: "read", address: base + 0x10 })
        );

        let mut short = valid;
        short.image_size = 0x20;
        short.site_read = base + 0x1C;
        // SAFETY: the short bound is checked before any read.
        assert_eq!(
            unsafe { check_mapped(&short) },
            Err(SiteMismatch::OutOfBounds { site: "read", offset: 0x1C, need: READ_BYTES.len(), have: 0x20 })
        );
    }

    #[test]
    fn r10_unusable_refuses_low_addresses_without_probing_and_checks_the_span() {
        let probed = std::cell::Cell::new(false);
        assert!(r10_unusable_with(0, |_| {
            probed.set(true);
            true
        }));
        assert!(r10_unusable_with(0xFFF, |_| {
            probed.set(true);
            true
        }));
        assert!(!probed.get(), "low r10 is refused before a probe");
        assert!(r10_unusable_with(0x1_0000, |_| false));
        assert!(!r10_unusable_with(0x1_0000, |_| true));

        let words = [0u64; 8];
        let live = words.as_ptr() as u64;
        assert!(readable_range(live, NODE_SPAN));
        assert!(!r10_unusable(live));
        assert!(!readable_range(0x10, 8));
        assert!(r10_unusable(0x10));
        assert!(r10_unusable(0));
        assert!(!readable_range(live, usize::MAX));
    }

    #[test]
    fn step_matches_only_an_access_violation_at_a_site_with_unusable_r10() {
        let diag = guard(false);
        let skip = guard(true);
        let bad = |value: u64| value == 0x8000;
        let at_read = BASE + READ;
        let at_write = BASE + WRITE;
        // Exception code and RIP must both match.
        assert_eq!(step(EXCEPTION_BREAKPOINT, at_read, 0x8000, &skip, 0, bad), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, BASE + READ - 4, 0x8000, &skip, 0, bad), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, BASE + WRITE + 4, 0x8000, &skip, 0, bad), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, BASE, 0x8000, &diag, 0, bad), Step::Pass);
        // r10 must be unusable.
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, at_read, 0x10000, &skip, 0, bad), Step::Pass);
        for site in [at_read, at_write] {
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

    #[test]
    fn power_of_two_names_the_observed_bucket_values() {
        for value in [0x8000u64, 0x200_0000, 0x1000_0000, 0x8_0000_0000, 1] {
            assert!(power_of_two(value), "{value:#x}");
        }
        for value in [0, 0x9B_0000, 0x56E7_5680_92C7_56C, 0x8001, 0xCB35] {
            assert!(!power_of_two(value), "{value:#x}");
        }
    }

    #[test]
    fn snapshot_reads_the_table_and_neighboring_bucket_slots_without_faulting() {
        let mut w = vec![0u64; TABLE_POINTER_AT / 8 + 4];
        let mut t = [0u64; 8];
        let mut buckets = [0u64; 32];
        let t_addr = t.as_ptr() as u64;
        let buckets_addr = buckets.as_ptr() as u64;
        w[TABLE_POINTER_AT / 8] = t_addr;
        t[0] = buckets_addr;
        t[1] = 0xCB35;
        t[2] = 0x76;
        t[5] = 0xD1BC_1C840;
        buckets[6] = 0x3333; // r9 - 4
        buckets[9] = 0x1111; // r9 - 1
        buckets[11] = 0x2222; // r9 + 1
        buckets[14] = 0x6666; // r9 + 4
        let w_addr = w.as_ptr() as u64;
        let snap = snapshot(Fault {
            site: "read",
            rip: BASE + READ,
            r9: 10,
            rdx: 0xCB35,
            r8: 0x6D,
            r10: 0x8_0000_0000,
            r11: 0xD1BC_1C840,
            w: w_addr,
        });
        assert_eq!(snap.t, Some(t_addr));
        assert_eq!(
            snap.table,
            Some(Table { buckets: buckets_addr, bucket_count: 0xCB35, in_use: 0x76, head: 0xD1BC_1C840 })
        );
        assert!(snap.power_of_two, "0x800000000 is 2^35");
        assert_eq!(snap.neighbors[0].delta, -4);
        assert_eq!(snap.neighbors[0].value, Some(0x3333));
        assert_eq!(snap.neighbors[3].delta, -1);
        assert_eq!(snap.neighbors[3].value, Some(0x1111));
        assert_eq!(snap.neighbors[4].delta, 1);
        assert_eq!(snap.neighbors[4].value, Some(0x2222));
        assert_eq!(snap.neighbors[7].delta, 4);
        assert_eq!(snap.neighbors[7].value, Some(0x6666));
        let line = Describe(&snap).to_string();
        for part in [
            "site=read",
            "r9=0xa",
            "rdx=0xcb35",
            "r8=0x6d",
            "r10=0x800000000",
            "r11=0xd1bc1c840",
            "T=0x",
            "buckets=0x",
            "bucket_count=0xcb35",
            "in_use=0x76",
            "head=0xd1bc1c840",
            "power_of_two=yes",
            "r9-1=0x1111",
            "r9+1=0x2222",
        ] {
            assert!(line.contains(part), "missing {part:?} in {line}");
        }
        assert!(line.contains(&format!("W={w_addr:#x}")), "{line}");
    }

    #[test]
    fn snapshot_of_unreadable_memory_and_unreadable_neighbors_is_marked() {
        let snap = snapshot(Fault {
            site: "write",
            rip: BASE + WRITE,
            r9: 0x862,
            rdx: 0xCB35,
            r8: 0x6D,
            r10: 0x9B_0000,
            r11: 0xEF_0000,
            w: 0x10,
        });
        assert_eq!(snap.t, None);
        assert_eq!(snap.table, None);
        assert!(!snap.power_of_two, "0x9b0000 is not a power of two");
        let line = Describe(&snap).to_string();
        assert!(line.contains("site=write"), "{line}");
        assert!(line.contains("W=0x10"), "{line}");
        assert!(line.contains("T=unreadable"), "{line}");
        assert!(line.contains("power_of_two=no"), "{line}");
        assert!(
            line.contains("neighbors=[r9-4=none r9-3=none r9-2=none r9-1=none r9+1=none r9+2=none r9+3=none r9+4=none]"),
            "{line}"
        );

        // Negative bucket indices are not read, and a slot that is not
        // readable reports no value.
        let buckets = 0x7FF8_0000_0000u64;
        let neighbors = neighbors_from(buckets, 1, |addr| if addr == buckets { Some(7) } else { None });
        assert_eq!(neighbors[0].delta, -4);
        assert_eq!(neighbors[0].slot, None, "r9-4 would be a negative bucket index");
        assert_eq!(neighbors[3].delta, -1);
        assert_eq!(neighbors[3].slot, Some(buckets));
        assert_eq!(neighbors[3].value, Some(7));
        assert_eq!(neighbors[4].delta, 1);
        assert_eq!(neighbors[4].slot, Some(buckets + 16));
        assert_eq!(neighbors[4].value, None, "an unreadable slot has no value");
        let text = DescribeNeighbors(&neighbors).to_string();
        assert!(text.contains("r9-1=0x7"), "{text}");
        assert!(text.contains("r9+1=unreadable"), "{text}");
    }

    /// `on_fault` with a fabricated access violation: what it returns and
    /// the `rip` it leaves.
    fn fault_with(site: usize, code: NTSTATUS, r10: u64) -> (i32, u64) {
        // SAFETY: zero is a valid value for every field used.
        let (mut record, mut context): (EXCEPTION_RECORD, CONTEXT) =
            unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
        record.ExceptionCode = code;
        record.ExceptionAddress = site as *mut c_void;
        context.Rip = site as u64;
        context.R9 = 0x862;
        context.Rdx = 0xCB35;
        context.R8 = 0x6D;
        context.R10 = r10;
        context.R11 = 0xD1BC_1C840;
        context.Rcx = 0x10;
        let mut info = EXCEPTION_POINTERS {
            ExceptionRecord: &mut record,
            ContextRecord: &mut context,
        };
        // SAFETY: the record and context live across the call.
        let action = unsafe { on_fault(&mut info) };
        (action, context.Rip)
    }

    #[test]
    fn installed_handler_catches_only_its_sites_with_unusable_r10_and_passes_on() {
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
        let at_write = BASE + WRITE;
        for (code, site, r10) in [
            (EXCEPTION_BREAKPOINT, at_read, 0x10u64),
            (EXCEPTION_ACCESS_VIOLATION, BASE + READ - 4, 0x10),
            (EXCEPTION_ACCESS_VIOLATION, BASE + 0x1000, 0x8000_0000_000),
        ] {
            assert_eq!(
                fault_with(site, code, r10),
                (EXCEPTION_CONTINUE_SEARCH, site as u64),
                "not ours: {code:#x} at {site:#x}"
            );
        }
        let readable = 0x1122_3344_5566_7788u64;
        let good = &readable as *const u64 as u64;
        for site in [at_read, at_write] {
            assert_eq!(
                fault_with(site, EXCEPTION_ACCESS_VIOLATION, good),
                (EXCEPTION_CONTINUE_SEARCH, site as u64),
                "a readable r10 is not this fault"
            );
        }
        // Ours, diagnostic only: the fault goes on to the crash handler unchanged.
        for site in [at_read, at_write] {
            assert_eq!(
                fault_with(site, EXCEPTION_ACCESS_VIOLATION, 0x8000),
                (EXCEPTION_CONTINUE_SEARCH, site as u64)
            );
        }
        assert_eq!(SKIPPED.load(Ordering::Relaxed), 0, "diagnostic mode skips nothing");
    }

    #[test]
    fn skip_mode_resumes_at_the_loop_tail_up_to_the_cap_then_passes_on() {
        let _serial = serial();
        assert_eq!(
            install_with(guard(true), |_| std::ptr::dangling_mut::<c_void>()),
            Install::Done
        );
        for n in 0..SKIP_CAP {
            let site = if n % 2 == 0 { BASE + READ } else { BASE + WRITE };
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
