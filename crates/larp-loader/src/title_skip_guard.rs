//! A nullable scene-node pointer set to bit 35 (`0x8_0000_0000`, T-741),
//! diagnosed (and optionally skipped past) at `title+0x5184e08`.
//!
//! The scene tree's node objects (`r12`, vtable `title+0x6632a00`) hold a
//! nullable pointer to a second object at `+0x40`; 15 of the 16 same-vtable
//! nodes caught in one dump had that field zero. A crash faulted in the
//! node box query (`title+0x5184d90`, prologue `title+0x5184d90`, fault site
//! `title+0x5184e08`): `mov rcx, [r12+0x40]` (`title+0x5184e00`) loaded
//! `0x8_0000_0000`, so the caller's `test rdi, rdi` no longer took the
//! "no second object" branch and the query executed
//! `mov rcx, [rcx+0x28]` at `title+0x5184e08` with `rcx` bit 35 only,
//! faulting on `0x8_0000_0028`. The healthy value was zero ("twin = NULL"),
//! not a live pointer one bit away, so the bit-35 repair of
//! [`crate::title_bit35_guard`] does not apply: writing the field back to
//! zero and returning the query's "found nothing" (`eax = 0`) is the
//! repair that matches the healthy path.
//!
//! This module adds an independent vectored exception handler that
//! recognizes only an access violation read at `title+0x5184e08` with the
//! exact frame of that crash:
//!
//! - `Info[0] == 0` (a read) and `Info[1] == Rcx + 0x28`;
//! - `Rcx == 0x8_0000_0000` (bit 35 only, so its twin is zero) and
//!   `Rcx == qword[R12+0x40]`, with `R12` readable for `0x50` bytes and
//!   `R12+0x40` writable;
//! - `Rbx == R13` (the resolved payload pointer the query passes along);
//! - `[Rsp+0x1b8] == base+0x5182d43` (return into the node visitor
//!   `title+0x5182750`), `[Rsp+0x4e8] == base+0x5183667` (its caller),
//!   `[Rsp+0x5a8] == base+0x5182310` (the visitor) and
//!   `[Rsp+0x7b8] == base+0x51822d8` (one of the visitor's own recursive
//!   calls), with the stack readable across them.
//!
//! By default the handler is log-only: a matched fault logs one structured
//! `title skip:` line (rate limited) and goes on to the crash report as it
//! would (`EXCEPTION_CONTINUE_SEARCH`), leaving the run's behaviour
//! unchanged. When `LARP_TITLE_SKIP=1` asked for skipping, up to
//! [`SKIP_CAP`] matched faults per process zero the node's `+0x40` field,
//! restore the query's saved registers from its frame (`rbx`, `rbp`, `rdi`,
//! `rsi`, `r12`, `r13`, `r14`, `r15` at `[rsp+0x178..0x1b0]`), set
//! `eax = 0`, pop the frame (`rsp += 0x1c0`) and resume at the saved
//! return address `title+0x5182d43` as if the query had returned "not
//! found": the caller stores `ebp = eax = 0`, takes its `cmpl $2, ebp;
//! jb` and `test ebp, ebp; je` paths and goes on with its node loop, the
//! same as when no second object is linked. Skipping discards a second
//! object link if the field was ever a live pointer and masks the symptom;
//! it is opt-in and capped so a widely damaged tree still ends the
//! process. `LARP_TITLE_SKIP_GUARD=0` leaves the title's code and faults
//! untouched. The handler acts only where the image's hash and the bytes
//! at its three code places match the tables byte for byte.

use std::ffi::{OsStr, c_void};
use std::fmt;
use std::ptr::null_mut;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    PVECTORED_EXCEPTION_HANDLER,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::table_clear_guard::{
    SiteMismatch, check_named_sites, read_qword, readable_range, writable_range,
};
use crate::title_bit35_guard::BIT35;

const SWITCH: &str = "LARP_TITLE_SKIP_GUARD";
const SKIP_SWITCH: &str = "LARP_TITLE_SKIP";
/// The BLAKE3 of the only build the offsets below are for.
const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// Addresses below this are never a mapped title pointer (the first 64 KiB
/// stay unallocated on Windows).
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// Most skips one process makes when skipping was asked for.
pub const SKIP_CAP: u32 = 4;

/// The query function `title+0x5184d90` prologue (the 32 bytes dumped; the
/// report calls its 26-byte prefix the frame setup).
const PROLOGUE: usize = 0x518_4d90;
const PROLOGUE_BYTES: [u8; 32] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x78, 0x01, 0x00, 0x00, 0xc5,
    0x78, 0x29, 0xac, 0x24, 0x60, 0x01, 0x00, 0x00, 0xc5, 0x78, 0x29, 0xa4,
];
/// The second-object load just before the fault: `mov rcx, [r12+0x40]; mov
/// rbx, rax; mov rcx, [rcx+0x28]` (the last seven bytes overlap the site).
const LOAD: usize = 0x518_4e00;
const LOAD_BYTES: [u8; 12] = [
    0x49, 0x8b, 0x4c, 0x24, 0x40, 0x48, 0x89, 0xc3, 0x48, 0x8b, 0x49, 0x28,
];
/// The faulting read `mov rcx, [rcx+0x28]` and the bytes that follow.
const SITE: usize = 0x518_4e08;
const SITE_BYTES: [u8; 15] = [
    0x48, 0x8b, 0x49, 0x28, 0xe8, 0xbf, 0x92, 0xeb, 0xff, 0x49, 0x89, 0xc7, 0x49, 0x8b, 0x44,
];

/// Return address in `title+0x5182750` at `[rsp+0x1b8]`.
const CALLER_RETURN: usize = 0x518_2d43;
/// Return address in `title+0x5183620` at `[rsp+0x4e8]`.
const VISIT_RETURN: usize = 0x518_3667;
/// Return address in `title+0x5182060` at `[rsp+0x5a8]`.
const VISITOR_RETURN: usize = 0x518_2310;
/// Return address of the visitor's own recursion at `[rsp+0x7b8]`.
const RECURSE_RETURN: usize = 0x518_22d8;
/// The stack the frame gate reads: up to `[rsp+0x7b8]`.
const STACK_SPAN: usize = 0x7c0;
/// The query's frame: `sub rsp, 0x178` below eight saved registers and the
/// return address.
const FRAME_SIZE: usize = 0x1c0;
/// Saved registers in the query's frame, lowest first.
const SAVED_RBX: usize = 0x178;
const SAVED_RBP: usize = 0x180;
const SAVED_RDI: usize = 0x188;
const SAVED_RSI: usize = 0x190;
const SAVED_R12: usize = 0x198;
const SAVED_R13: usize = 0x1a0;
const SAVED_R14: usize = 0x1a8;
const SAVED_R15: usize = 0x1b0;
const SAVED_RETURN: usize = 0x1b8;
/// The node fields the gate and the log read (`r12+0x00..0x50`).
const NODE_SPAN: usize = 0x50;
const NODE_HANDLE_AT: usize = 0x28;
const NODE_FIELD38_AT: usize = 0x38;
const NODE_SECOND_AT: usize = 0x40;
const NODE_FIELD48_AT: usize = 0x48;
/// The faulting read offsets the bad pointer by `0x28`.
const FAULT_OFFSET: u64 = 0x28;
/// The bad value observed: bit 35 alone, so its twin is zero.
const BAD_VALUE: u64 = BIT35;

/// The guard the handler acts for: set before the handler is registered (so
/// the handler never sees half an install), and taken back when the
/// registration fails, so that a later install can try again. Null: none.
static GUARD: AtomicPtr<Guard> = AtomicPtr::new(null_mut());
/// Matched faults logged in diagnostic mode, for rate limiting.
static HITS: AtomicU32 = AtomicU32::new(0);
/// Skips made since process start, capped at [`SKIP_CAP`].
static SKIPPED: AtomicU32 = AtomicU32::new(0);
/// Whether the cap-reached line has been logged.
static CAP_SAID: AtomicBool = AtomicBool::new(false);
/// Serializes install: the guard is published before registration, taken
/// back when registration fails, and the exception path stays lock-free.
static INSTALL_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Guard {
    base: usize,
    site: usize,
    skip: bool,
}

/// The matched crash frame, snapshot safely for the log and the skip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frame {
    node: u64,
    bad: u64,
    payload: u64,
    handle: Option<u64>,
    field38: Option<u64>,
    field48: Option<u64>,
    saved_rdi: Option<u64>,
    saved_rbp: Option<u64>,
    saved_rsi: Option<u64>,
    ret: u64,
}

/// The exact frame shape of the nullable second-object fault
/// (`title+0x5184e08`): returns the node and payload details when every
/// register, stack return address and node field matches the crash, and
/// the node's `+0x40` field is writable. Read-only.
fn frame_shape(context: &CONTEXT, base: usize, faulted: u64) -> Option<Frame> {
    let bad = context.Rcx;
    let node = context.R12;
    let rbx = context.Rbx;
    let r13 = context.R13;
    let rsp = context.Rsp;
    if bad != BAD_VALUE || rbx != r13 {
        return None;
    }
    if faulted != bad.checked_add(FAULT_OFFSET)? {
        return None;
    }
    if node < MIN_VALID_ADDRESS || !readable_range(node, NODE_SPAN) {
        return None;
    }
    let second_at = node.checked_add(NODE_SECOND_AT as u64)?;
    if read_qword(second_at)? != bad {
        return None;
    }
    if !writable_range(second_at, 8) {
        return None;
    }
    if rsp & 0x7 != 0 || !readable_range(rsp, STACK_SPAN) {
        return None;
    }
    let base = base as u64;
    let ret = read_qword(rsp.checked_add(SAVED_RETURN as u64)?)?;
    if ret != base.checked_add(CALLER_RETURN as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x4e8)?)? != base.checked_add(VISIT_RETURN as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x5a8)?)? != base.checked_add(VISITOR_RETURN as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0x7b8)?)? != base.checked_add(RECURSE_RETURN as u64)? {
        return None;
    }
    Some(Frame {
        node,
        bad,
        payload: rbx,
        handle: read_qword(node.checked_add(NODE_HANDLE_AT as u64)?),
        field38: read_qword(node.checked_add(NODE_FIELD38_AT as u64)?),
        field48: read_qword(node.checked_add(NODE_FIELD48_AT as u64)?),
        saved_rdi: read_qword(rsp.checked_add(SAVED_RDI as u64)?),
        saved_rbp: read_qword(rsp.checked_add(SAVED_RBP as u64)?),
        saved_rsi: read_qword(rsp.checked_add(SAVED_RSI as u64)?),
        ret,
    })
}

/// Zeroes the node's nullable second-object field, restores the query's
/// saved registers from its frame, sets `eax = 0` and pops the frame to the
/// saved return address. Returns `false` (changing nothing) when a saved
/// word cannot be read.
fn apply_skip(context: &mut CONTEXT, frame: &Frame) -> bool {
    let rsp = context.Rsp;
    let read = |at: usize| rsp.checked_add(at as u64).and_then(read_qword);
    let (Some(rbx), Some(rbp), Some(rdi), Some(rsi)) =
        (read(SAVED_RBX), read(SAVED_RBP), read(SAVED_RDI), read(SAVED_RSI))
    else {
        return false;
    };
    let (Some(r12), Some(r13), Some(r14), Some(r15)) =
        (read(SAVED_R12), read(SAVED_R13), read(SAVED_R14), read(SAVED_R15))
    else {
        return false;
    };
    let Some(ret) = read(SAVED_RETURN) else {
        return false;
    };
    // SAFETY: `frame_shape` confirmed `node+0x40` is committed and writable.
    unsafe {
        (frame.node.wrapping_add(NODE_SECOND_AT as u64) as *mut u64).write_unaligned(0);
    }
    context.Rbx = rbx;
    context.Rbp = rbp;
    context.Rdi = rdi;
    context.Rsi = rsi;
    context.R12 = r12;
    context.R13 = r13;
    context.R14 = r14;
    context.R15 = r15;
    context.Rax = 0;
    context.Rip = ret;
    context.Rsp = rsp.wrapping_add(FRAME_SIZE as u64);
    true
}

/// What the handler does with one exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Not ours: pass it on with no diagnostic.
    Pass,
    /// Ours, diagnostic only: log and pass it on.
    Report,
    /// Ours, skipping asked for and within the cap: zero the field and
    /// resume as if the query returned 0.
    Skip,
    /// Ours, but the process used its skips: log once and pass it on.
    CapReached,
}

fn step(code: NTSTATUS, read: bool, rip: usize, guard: &Guard, skipped: u32, matched: bool) -> Step {
    if code != EXCEPTION_ACCESS_VIOLATION || !read {
        return Step::Pass;
    }
    if rip != guard.site || !matched {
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

/// One matched frame as the handler's log line prints it. `fmt::Display`
/// formats into the deferred log's stack buffer, so the handler allocates
/// nothing.
struct Describe<'a> {
    frame: &'a Frame,
    tid: u32,
    rip: usize,
}

impl fmt::Display for Describe<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fr = self.frame;
        write!(
            f,
            "tid={:#x} rip={:#x} rcx={:#x} twin={:#x} node={:#x} handle={} rbx={:#x} node38={} node48={} saved_rdi={} \
             flags_rbp={} flags_rsi={} ret={:#x}",
            self.tid,
            self.rip,
            fr.bad,
            fr.bad ^ BIT35,
            fr.node,
            DescribeHex(fr.handle),
            fr.payload,
            DescribeHex(fr.field38),
            DescribeHex(fr.field48),
            DescribeHex(fr.saved_rdi),
            DescribeHex(fr.saved_rbp),
            DescribeHex(fr.saved_rsi),
            fr.ret,
        )
    }
}

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its site.
    unsafe { handle(info) }
}

/// The handler's work: recognize the fault, snapshot the node, and (when
/// asked and still under the cap) return 0 from the query.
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
    let faulted = record.ExceptionInformation[1] as u64;
    loop {
        let skipped = SKIPPED.load(Ordering::Relaxed);
        let frame = frame_shape(context, guard.base, faulted);
        match step(record.ExceptionCode, true, rip, guard, skipped, frame.is_some()) {
            Step::Pass => return EXCEPTION_CONTINUE_SEARCH,
            Step::Report => {
                let Some(frame) = frame else {
                    return EXCEPTION_CONTINUE_SEARCH;
                };
                let n = HITS.fetch_add(1, Ordering::Relaxed).saturating_add(1);
                if n <= 8 || n.is_power_of_two() {
                    larp_core::deferred_log::log(format_args!(
                        "title skip: corrupt nullable node pointer at title+{:#x}, fault goes on ({n} hits): {}",
                        rip.wrapping_sub(guard.base),
                        Describe {
                            frame: &frame,
                            tid: unsafe { GetCurrentThreadId() },
                            rip,
                        }
                    ));
                }
                return EXCEPTION_CONTINUE_SEARCH;
            }
            Step::Skip => {
                let Some(frame) = frame else {
                    return EXCEPTION_CONTINUE_SEARCH;
                };
                if SKIPPED
                    .compare_exchange_weak(skipped, skipped.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    if !apply_skip(context, &frame) {
                        larp_core::deferred_log::log(format_args!(
                            "title skip: could not restore the query frame at title+{:#x}, fault goes on: {}",
                            rip.wrapping_sub(guard.base),
                            Describe {
                                frame: &frame,
                                tid: unsafe { GetCurrentThreadId() },
                                rip,
                            }
                        ));
                        return EXCEPTION_CONTINUE_SEARCH;
                    }
                    larp_core::deferred_log::log(format_args!(
                        "title skip: skipped corrupt nullable node pointer {} of {} at title+{:#x}: {}",
                        skipped.saturating_add(1),
                        SKIP_CAP,
                        rip.wrapping_sub(guard.base),
                        Describe {
                            frame: &frame,
                            tid: unsafe { GetCurrentThreadId() },
                            rip,
                        }
                    ));
                    return EXCEPTION_CONTINUE_EXECUTION;
                }
            }
            Step::CapReached => {
                if !CAP_SAID.swap(true, Ordering::Relaxed) {
                    let Some(frame) = frame else {
                        return EXCEPTION_CONTINUE_SEARCH;
                    };
                    larp_core::deferred_log::log(format_args!(
                        "title skip: skip cap of {} reached at title+{:#x}, fault goes on: {}",
                        SKIP_CAP,
                        rip.wrapping_sub(guard.base),
                        Describe {
                            frame: &frame,
                            tid: unsafe { GetCurrentThreadId() },
                            rip,
                        }
                    ));
                }
                return EXCEPTION_CONTINUE_SEARCH;
            }
        }
    }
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

/// The three byte checks, by name and offset in the image.
const CHECKS: [(&str, usize, &[u8]); 3] = [
    ("prologue", PROLOGUE, &PROLOGUE_BYTES),
    ("load", LOAD, &LOAD_BYTES),
    ("site", SITE, &SITE_BYTES),
];

/// The last offset the checks reach, checked against the image size.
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

/// Checks the mapped image at `base` for the three expected code places.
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

/// Whether the skip switch asked for skipping: only the exact word `1`.
fn skip_asked(value: Option<&OsStr>) -> bool {
    value == Some(OsStr::new("1"))
}

/// Places the nullable-pointer guard for the image at `base`, whose
/// original BLAKE3 is `hash`, unless `LARP_TITLE_SKIP_GUARD=0`. Skipping is
/// off unless `LARP_TITLE_SKIP=1`.
///
/// # Safety
/// The image is mapped at `base`, stays so, and no title thread runs yet.
pub unsafe fn install(hash: &str, base: usize, image_size: usize) {
    const WITHOUT: &str = "a nullable scene-node pointer set to 0x800000000 keeps ending the run at title+0x5184e08";
    if larp_core::switch::asked(SWITCH) == Some(false) {
        tracing::info!("title skip: the title's code and faults stay as they are ({SWITCH}=0); {WITHOUT}");
        return;
    }
    if hash != BUILD {
        tracing::debug!("title skip: another build; {WITHOUT}");
        return;
    }
    match unsafe { check_mapped(base, image_size) } {
        Ok(()) => {}
        Err(why) => {
            tracing::warn!("title skip: {why}; {WITHOUT}");
            return;
        }
    }
    let skip = skip_asked(std::env::var_os(SKIP_SWITCH).as_deref());
    let guard = Guard { base, site: base + SITE, skip };
    let result = install_with(guard, |handler| {
        // Ahead of the crash report's handler, which reports this fault as a
        // first-chance exception; every non-matching exception goes on to the search.
        // SAFETY: the handler reads validated memory and changes the context
        // only for its one site with the exact crash frame.
        unsafe { AddVectoredExceptionHandler(1, handler) }
    });
    match result {
        Install::Done => tracing::info!(
            "hook: title skip guard placed (title+{:#x}, {}, skip={skip})",
            SITE,
            if skip { "skip" } else { "log-only" }
        ),
        Install::AlreadyInstalled => tracing::debug!("title skip: guard already in place"),
        Install::RegistrationFailed => {
            tracing::warn!("title skip: the system did not register the exception handler; {WITHOUT}")
        }
        Install::ImageMismatch(why) => tracing::warn!("title skip: {why}; {WITHOUT}"),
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

    fn guard(skip: bool) -> Guard {
        Guard { base: BASE, site: BASE + SITE, skip }
    }

    fn put_q(buf: &mut [u8], at: usize, value: u64) {
        buf[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn the_code_checks_name_the_expected_tables_and_reject_any_difference() {
        assert_eq!(CHECKS[0], ("prologue", PROLOGUE, PROLOGUE_BYTES.as_slice()));
        assert_eq!(CHECKS[1], ("load", LOAD, LOAD_BYTES.as_slice()));
        assert_eq!(CHECKS[2], ("site", SITE, SITE_BYTES.as_slice()));
        assert_eq!(CHECKS.len(), 3);
        // The load's last four bytes are the site's first four
        // (`mov rcx, [rcx+0x28]`): the two tables cross-check each other.
        assert_eq!(LOAD_BYTES[8..12], SITE_BYTES[0..4]);
        assert_eq!(PROLOGUE_BYTES[12..19], [0x48, 0x81, 0xec, 0x78, 0x01, 0x00, 0x00], "sub rsp, 0x178");
        // The prologue's frame agrees with the skip's frame offsets:
        // 8 saved registers + return address + 0x178 = FRAME_SIZE, and the
        // return address sits at FRAME_SIZE - 8.
        assert_eq!(8 * 8 + 0x178 + 8, FRAME_SIZE);
        assert_eq!(SAVED_RETURN, FRAME_SIZE - 8);

        let mut image = vec![0u8; 0x100];
        let sites: [(&str, usize, &[u8]); 3] = [
            ("prologue", 0x00, PROLOGUE_BYTES.as_slice()),
            ("load", 0x40, LOAD_BYTES.as_slice()),
            ("site", 0x48, SITE_BYTES.as_slice()),
        ];
        for &(_, at, bytes) in &sites {
            image[at..at + bytes.len()].copy_from_slice(bytes);
        }
        assert_eq!(check_named_sites(&image, &sites), Ok(()));
        for (name, at, bytes) in sites {
            for i in 0..bytes.len() {
                let mut changed = image.clone();
                changed[at + i] ^= 0x01;
                // The site's first four bytes are the load's last four, so a
                // flip there is reported at the load (checked first).
                let expected_site = if name == "site" && at + i < 0x40 + LOAD_BYTES.len() { "load" } else { name };
                assert_eq!(
                    check_named_sites(&changed, &sites),
                    Err(SiteMismatch::Byte {
                        site: expected_site,
                        offset: at + i,
                        expected: bytes[i],
                        found: bytes[i] ^ 0x01,
                    }),
                    "{name} byte {i}"
                );
            }
        }
        assert_eq!(
            check_end(SITE + SITE_BYTES.len() - 1),
            Err(SiteMismatch::OutOfBounds {
                site: "site",
                offset: SITE,
                need: SITE_BYTES.len(),
                have: SITE + SITE_BYTES.len() - 1,
            })
        );
        // `check_end` accepts an image that reaches the last checked byte and
        // `check_mapped` fails closed (before any read) on a smaller one.
        let end = SITE + SITE_BYTES.len();
        assert_eq!(check_end(end), Ok(end));
        assert_eq!(
            unsafe { check_mapped(image.as_ptr() as usize, image.len()) },
            Err(SiteMismatch::OutOfBounds { site: "prologue", offset: PROLOGUE, need: PROLOGUE_BYTES.len(), have: image.len() })
        );
        assert!(check_end(0).is_err());
    }

    /// A crash-like frame: `stack` is the query's stack with the saved
    /// registers and four return addresses, `node` the 0x50-byte node whose
    /// `+0x40` holds `0x8_0000_0000`.
    fn crash_context(stack: &mut [u8], node: &mut [u8], base: usize) -> CONTEXT {
        let rsp = stack.as_mut_ptr() as u64;
        let node_at = node.as_ptr() as u64;
        put_q(stack, SAVED_RBX, 0xD387_3D0F0);
        put_q(stack, SAVED_RBP, 0x51);
        put_q(stack, SAVED_RDI, BAD_VALUE);
        put_q(stack, SAVED_RSI, 0x71);
        put_q(stack, SAVED_R12, node_at);
        put_q(stack, SAVED_R13, 0xD387_3D0F0);
        put_q(stack, SAVED_R14, 0xD3A4_FB0F0);
        put_q(stack, SAVED_R15, 0xD3A4_FB000);
        put_q(stack, SAVED_RETURN, (base + CALLER_RETURN) as u64);
        put_q(stack, 0x4e8, (base + VISIT_RETURN) as u64);
        put_q(stack, 0x5a8, (base + VISITOR_RETURN) as u64);
        put_q(stack, 0x7b8, (base + RECURSE_RETURN) as u64);
        put_q(node, NODE_HANDLE_AT, 0xD3CD_3BC90);
        put_q(node, NODE_FIELD38_AT, 0);
        put_q(node, NODE_SECOND_AT, BAD_VALUE);
        put_q(node, NODE_FIELD48_AT, 0x7E00_0000_5000B);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rcx = BAD_VALUE;
        context.R12 = node_at;
        context.Rbx = 0xD387_3D0F0;
        context.R13 = 0xD387_3D0F0;
        context.Rsp = rsp;
        context.Rip = (base + SITE) as u64;
        context
    }

    #[test]
    fn frame_shape_accepts_the_crash_frame_and_rejects_changes() {
        let mut stack = vec![0u8; STACK_SPAN + 0x40];
        let mut node = vec![0u8; NODE_SPAN];
        let context = crash_context(&mut stack, &mut node, BASE);
        let node_at = node.as_ptr() as u64;
        let faulted = BAD_VALUE + FAULT_OFFSET;
        let frame = frame_shape(&context, BASE, faulted).expect("the crash frame matches");
        assert_eq!(frame.node, node_at);
        assert_eq!(frame.bad, BAD_VALUE);
        assert_eq!(frame.payload, 0xD387_3D0F0);
        assert_eq!(frame.handle, Some(0xD3CD_3BC90));
        assert_eq!(frame.field38, Some(0));
        assert_eq!(frame.field48, Some(0x7E00_0000_5000B));
        assert_eq!(frame.saved_rdi, Some(BAD_VALUE));
        assert_eq!(frame.saved_rbp, Some(0x51));
        assert_eq!(frame.saved_rsi, Some(0x71));
        assert_eq!(frame.ret, (BASE + CALLER_RETURN) as u64);

        // The fault address must be rcx+0x28.
        assert_eq!(frame_shape(&context, BASE, faulted + 1), None);
        assert_eq!(frame_shape(&context, BASE, 0x28), None);

        // Bit-35 must be set alone: a live twin is not this fault.
        let mut stack2 = vec![0u8; STACK_SPAN + 0x40];
        let mut node2 = vec![0u8; NODE_SPAN];
        let mut live_context = crash_context(&mut stack2, &mut node2, BASE);
        let live = 0xD_3A4_FB180u64;
        live_context.Rcx = live;
        put_q(&mut node2, NODE_SECOND_AT, live);
        assert_eq!(frame_shape(&live_context, BASE, live + FAULT_OFFSET), None);

        let mut stack = vec![0u8; STACK_SPAN + 0x40];
        let mut node = vec![0u8; NODE_SPAN];
        let mut context = crash_context(&mut stack, &mut node, BASE);
        // Wrong payload registers reject.
        context.Rbx += 8;
        assert_eq!(frame_shape(&context, BASE, faulted), None);
        crash_reset(&mut context, &mut stack, &mut node, BASE);
        context.R13 += 8;
        assert_eq!(frame_shape(&context, BASE, faulted), None);
        // The node's +0x40 must hold rcx.
        crash_reset(&mut context, &mut stack, &mut node, BASE);
        put_q(&mut node, NODE_SECOND_AT, 0);
        assert_eq!(frame_shape(&context, BASE, faulted), None);
        // Each of the four return addresses is required.
        for at in [SAVED_RETURN, 0x4e8, 0x5a8, 0x7b8] {
            crash_reset(&mut context, &mut stack, &mut node, BASE);
            let saved = read_qword(stack.as_ptr() as u64 + at as u64).expect("readable stack");
            put_q(&mut stack, at, saved + 1);
            assert_eq!(frame_shape(&context, BASE, faulted), None, "stack slot {at:#x}");
            put_q(&mut stack, at, 0);
            assert_eq!(frame_shape(&context, BASE, faulted), None, "stack slot {at:#x} zero");
        }
        // A misaligned stack rejects.
        crash_reset(&mut context, &mut stack, &mut node, BASE);
        context.Rsp += 4;
        assert_eq!(frame_shape(&context, BASE, faulted), None);
        // A low or unreadable node rejects.
        crash_reset(&mut context, &mut stack, &mut node, BASE);
        context.R12 = 0x10;
        assert_eq!(frame_shape(&context, BASE, faulted), None);
    }

    fn crash_reset(
        context: &mut CONTEXT,
        stack: &mut [u8],
        node: &mut [u8],
        base: usize,
    ) {
        stack.fill(0);
        node.fill(0);
        let fresh = crash_context(stack, node, base);
        *context = fresh;
    }

    #[test]
    fn step_matches_only_a_matched_read_at_the_site_and_honours_skip_and_cap() {
        let diag = guard(false);
        let skip = guard(true);
        let at = BASE + SITE;
        // Exception code, read kind, RIP and the frame must all match.
        assert_eq!(step(EXCEPTION_BREAKPOINT, true, at, &skip, 0, true), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, false, at, &skip, 0, true), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, BASE + SITE - 4, &skip, 0, true), Step::Pass);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, at, &skip, 0, false), Step::Pass);
        // Diagnostic mode never skips, whatever the count.
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, at, &diag, 0, true), Step::Report);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, at, &diag, SKIP_CAP, true), Step::Report);
        // Skip mode skips below the cap and reports at it.
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, at, &skip, 0, true), Step::Skip);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, at, &skip, SKIP_CAP - 1, true), Step::Skip);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, at, &skip, SKIP_CAP, true), Step::CapReached);
        assert_eq!(step(EXCEPTION_ACCESS_VIOLATION, true, at, &skip, SKIP_CAP + 1, true), Step::CapReached);
    }

    #[test]
    fn apply_skip_zeroes_the_node_field_restores_registers_and_returns_to_the_caller() {
        let mut stack = vec![0u8; STACK_SPAN + 0x40];
        let mut node = vec![0u8; NODE_SPAN];
        let mut context = crash_context(&mut stack, &mut node, BASE);
        let node_at = node.as_ptr() as u64;
        let rsp = context.Rsp;
        let faulted = BAD_VALUE + FAULT_OFFSET;
        let frame = frame_shape(&context, BASE, faulted).expect("matches");
        assert!(apply_skip(&mut context, &frame));
        // The node's nullable pointer is zero again.
        assert_eq!(read_qword(node_at + NODE_SECOND_AT as u64), Some(0));
        // The other node fields and the stack frame were not changed.
        assert_eq!(read_qword(node_at + NODE_HANDLE_AT as u64), Some(0xD3CD_3BC90));
        assert_eq!(read_qword(node_at + NODE_FIELD48_AT as u64), Some(0x7E00_0000_5000B));
        assert_eq!(read_qword(rsp + SAVED_RETURN as u64), Some((BASE + CALLER_RETURN) as u64));
        // The query's saved registers are back, eax is 0, and the frame is popped.
        assert_eq!(context.Rbx, 0xD387_3D0F0);
        assert_eq!(context.Rbp, 0x51);
        assert_eq!(context.Rdi, BAD_VALUE);
        assert_eq!(context.Rsi, 0x71);
        assert_eq!(context.R12, node_at);
        assert_eq!(context.R13, 0xD387_3D0F0);
        assert_eq!(context.R14, 0xD3A4_FB0F0);
        assert_eq!(context.R15, 0xD3A4_FB000);
        assert_eq!(context.Rax, 0);
        assert_eq!(context.Rip, (BASE + CALLER_RETURN) as u64);
        assert_eq!(context.Rsp, rsp + FRAME_SIZE as u64);
        // The fault is not this shape any more: the field reads zero.
        assert_eq!(frame_shape(&context, BASE, faulted), None);
    }

    #[test]
    fn skip_asked_only_opts_in_on_exactly_one() {
        assert!(skip_asked(Some(OsStr::new("1"))));
        for word in ["0", "", "true", "yes", "on", "11", " 1"] {
            assert!(!skip_asked(Some(OsStr::new(word))), "{word:?}");
        }
        assert!(!skip_asked(None));
    }

    /// `on_fault` with a fabricated access violation on the crash frame:
    /// what it returns, the rip and registers it leaves, the node's +0x40.
    #[allow(clippy::too_many_arguments)]
    fn fault_with(
        stack: &mut [u8],
        node: &mut [u8],
        base: usize,
        code: NTSTATUS,
        read: bool,
        rip: usize,
        faulted: u64,
    ) -> (i32, CONTEXT) {
        let mut context = crash_context(stack, node, base);
        // SAFETY: zero is a valid value for every field used.
        let mut record: EXCEPTION_RECORD = unsafe { std::mem::zeroed() };
        record.ExceptionCode = code;
        record.ExceptionAddress = rip as *mut c_void;
        record.NumberParameters = 2;
        record.ExceptionInformation[0] = usize::from(!read);
        record.ExceptionInformation[1] = faulted as usize;
        context.Rip = rip as u64;
        let mut info = EXCEPTION_POINTERS {
            ExceptionRecord: &mut record,
            ContextRecord: &mut context,
        };
        // SAFETY: the record and context live across the call.
        let action = unsafe { on_fault(&mut info) };
        (action, context)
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

        let mut stack = vec![0u8; STACK_SPAN + 0x40];
        let mut node = vec![0u8; NODE_SPAN];
        let node_at = node.as_ptr() as u64;
        let at = BASE + SITE;
        let faulted = BAD_VALUE + FAULT_OFFSET;
        // Wrong code, wrong rip, or a write fault: not ours, no change.
        for (code, read, rip) in [
            (EXCEPTION_BREAKPOINT, true, at),
            (EXCEPTION_ACCESS_VIOLATION, false, at),
            (EXCEPTION_ACCESS_VIOLATION, true, BASE + SITE - 4),
        ] {
            let (action, context) = fault_with(&mut stack, &mut node, BASE, code, read, rip, faulted);
            assert_eq!(action, EXCEPTION_CONTINUE_SEARCH);
            assert_eq!(context.Rip, rip as u64);
            assert_eq!(read_qword(node_at + NODE_SECOND_AT as u64), Some(BAD_VALUE));
        }
        // A wrong fault address is not ours either.
        let (action, context) = fault_with(&mut stack, &mut node, BASE, EXCEPTION_ACCESS_VIOLATION, true, at, 0x28);
        assert_eq!(action, EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(context.Rip, at as u64);
        // Ours, diagnostic only: the fault goes on unchanged and nothing is written.
        let (action, context) = fault_with(&mut stack, &mut node, BASE, EXCEPTION_ACCESS_VIOLATION, true, at, faulted);
        assert_eq!(action, EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(context.Rip, at as u64);
        assert_eq!(context.Rsp, stack.as_ptr() as u64);
        assert_eq!(context.Rax, 0);
        assert_eq!(context.Rcx, BAD_VALUE);
        assert_eq!(read_qword(node_at + NODE_SECOND_AT as u64), Some(BAD_VALUE));
        assert_eq!(SKIPPED.load(Ordering::Relaxed), 0, "diagnostic mode skips nothing");
        assert_eq!(HITS.load(Ordering::Relaxed), 1, "the diagnostic counted the hit");
    }

    #[test]
    fn skip_mode_resumes_as_if_the_query_returned_zero_up_to_the_cap_then_passes_on() {
        let _serial = serial();
        assert_eq!(
            install_with(guard(true), |_| std::ptr::dangling_mut::<c_void>()),
            Install::Done
        );
        let at = BASE + SITE;
        let faulted = BAD_VALUE + FAULT_OFFSET;
        for n in 0..SKIP_CAP {
            let mut stack = vec![0u8; STACK_SPAN + 0x40];
            let mut node = vec![0u8; NODE_SPAN];
            let node_at = node.as_ptr() as u64;
            let rsp = stack.as_ptr() as u64;
            let (action, context) =
                fault_with(&mut stack, &mut node, BASE, EXCEPTION_ACCESS_VIOLATION, true, at, faulted);
            assert_eq!(action, EXCEPTION_CONTINUE_EXECUTION, "skip {n}");
            assert_eq!(context.Rip, (BASE + CALLER_RETURN) as u64);
            assert_eq!(context.Rsp, rsp + FRAME_SIZE as u64);
            assert_eq!(context.Rax, 0);
            assert_eq!(context.Rbx, 0xD387_3D0F0);
            assert_eq!(read_qword(node_at + NODE_SECOND_AT as u64), Some(0));
            assert_eq!(SKIPPED.load(Ordering::Relaxed), n + 1);
        }
        // Past the cap the fault goes on unchanged.
        let mut stack = vec![0u8; STACK_SPAN + 0x40];
        let mut node = vec![0u8; NODE_SPAN];
        let node_at = node.as_ptr() as u64;
        let (action, context) =
            fault_with(&mut stack, &mut node, BASE, EXCEPTION_ACCESS_VIOLATION, true, at, faulted);
        assert_eq!(action, EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(context.Rip, at as u64);
        assert_eq!(read_qword(node_at + NODE_SECOND_AT as u64), Some(BAD_VALUE));
        assert_eq!(SKIPPED.load(Ordering::Relaxed), SKIP_CAP);
        assert!(CAP_SAID.load(Ordering::Relaxed), "the cap is reported once");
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
