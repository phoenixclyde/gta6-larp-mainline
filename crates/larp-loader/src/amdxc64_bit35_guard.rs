//! The AMD driver's Reset sub-object pointer that gained bit 35
//! (`0x8_0000_0000`), repaired where the committed twin and its vtable prove
//! the value.
//!
//! `ID3D12GraphicsCommandList::Reset` reaches amdxc64's Reset path
//! (`amdxc64+0x1a3800` -> `+0x1a3d50`), which calls the driver object's virtual
//! method at `amdxc64+0x46d1e0` (slot `+0x20` of `[rbx]`'s vtable). That
//! method loads a pointer to an embedded sub-object from `[rbx+0xb60]` and
//! reads the sub-object's vtable through it (`mov r9, [rcx]` at
//! `amdxc64+0x46d217`). One crash had that slot with bit 35 set
//! (`0x8381043b20` stored as `0x8b81043b20`), so the read faulted in free
//! address space while the sub-object, `rbx+0x2300` in the same committed
//! allocation, was intact one bit away.
//!
//! amdxc64 loads with the D3D12 device after larp starts, so there is no
//! startup point at which to place a guard in its image. Instead [`install`]
//! registers the vectored exception handler at startup, and the handler
//! locates the image lazily on a fault: the module base is taken as
//! `Rip - 0x46d217` only when it is 64 KiB-aligned, the 32 bytes at `Rip` are
//! exactly the ones that faulted, the 24 bytes at `base+0x46d1e0` are the
//! function's entry, and every gate below holds:
//!
//! - the exception is an access violation with `Info[0] == 0` (a read);
//! - `Rip` is the faulting instruction and `Info[1] == Rcx == [Rbx+0xb60]`;
//! - `Rbx` is 8-aligned and readable with `[Rbx] == base+0x5bce8a8`, the
//!   vtable of the driver object the crash's `rbx` was;
//! - `Rdx == Rsi`, 8-aligned and readable, with `[Rsi] == base+0x5bd46d0`;
//! - `[Rsp+0x28] == base+0x1a3d9a`, the return into `0x1a3d50`, and
//!   `[Rsp+0xf8] == base+0x1a3976`, the return into `0x1a3800`;
//! - the twin `Rcx ^ 0x8_0000_0000` is readable and its first qword, the
//!   sub-object's vtable, lies inside the amdxc64 image with its `+0x18` slot
//!   (the method the function calls next) inside the driver's code; and
//!   `[Rbx+0xb60]` is writable for the repair.
//!
//! The repair writes the twin to `[Rbx+0xb60]` and to `Rcx` and leaves `Rip`
//! alone, so `mov r9, [rcx]` re-executes against the committed sub-object and
//! the virtual call at `+0x46d21a` follows the twin's own vtable; one
//! structured line (`amdxc64 bit35:`) is logged. Every other fault goes on to
//! the crash report as it would. At most [`REPAIR_CAP`] repairs per process,
//! then the fault goes on as before. `LARP_AMDX64_BIT35_GUARD=0` leaves the
//! driver's code and faults untouched.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION;
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::table_clear_guard::{read_qword, readable_range, writable_range};
use crate::title_bit35_guard::BIT35;

const SWITCH: &str = "LARP_AMDX64_BIT35_GUARD";
const MIN_VALID_ADDRESS: u64 = 0x1_0000;
/// Most repairs one process makes before the fault goes on.
pub const REPAIR_CAP: u32 = 32;

/// Offset of the faulting `mov r9, [rcx]` in amdxc64 (8.18.10.0514).
const SITE: usize = 0x46d2_17;
/// The faulting instruction and the following 29 bytes of its function.
const SITE_BYTES: [u8; 32] = [
    0x4c, 0x8b, 0x09, 0x49, 0x8b, 0x41, 0x18, 0xff, 0x15, 0xbc, 0x66, 0x23, 0x03, 0x48, 0x8b, 0x8b, 0x70, 0x22, 0x00, 0x00,
    0x48, 0x85, 0xc9, 0x74, 0x14, 0x48, 0x8b, 0x01, 0x44, 0x0f, 0xb6, 0xc7,
];
/// Offset of the faulting function's entry, `[rbx]`'s vtable slot `+0x20`.
const PROLOGUE: usize = 0x46d1_e0;
/// The function's first 24 bytes (`push rdi; sub rsp,0x20; movzx edi,r8b; ...`).
const PROLOGUE_BYTES: [u8; 24] = [
    0x48, 0x89, 0x5c, 0x24, 0x08, 0x48, 0x89, 0x6c, 0x24, 0x10, 0x48, 0x89, 0x74, 0x24, 0x18, 0x57, 0x48, 0x83, 0xec, 0x20,
    0x41, 0x0f, 0xb6, 0xf8,
];
/// Offset of `[rbx]`'s vtable slot that holds the faulting function.
const DISPATCH_AT: usize = 0x20;
/// Offset of the sub-object pointer in `rbx`: `mov rcx, [rbx+0xb60]`.
const CURSOR_AT: usize = 0xb60;
/// Vtable of the driver object in `rbx`.
const OBJECT_VTABLE: usize = 0x5bce_8a8;
/// Vtable of the argument object in `rdx`/`rsi`.
const ARG_VTABLE: usize = 0x5bd4_6d0;
/// Return address in `0x1a3d50` at `[rsp+0x28]`.
const CALLER_RETURN: usize = 0x1a3d_9a;
/// Return address in `0x1a3800` at `[rsp+0xf8]`.
const OUTER_RETURN: usize = 0x1a39_76;
/// The vtable slot the faulting function calls next: `mov rax, [r9+0x18]`.
const CALL_AT: usize = 0x18;
/// `SizeOfImage` of the amdxc64 build the offsets above are for.
const IMAGE_SIZE: u64 = 0x8a79_000;
/// The `.text` span of that image; a vtable's called slot must lie in it.
const TEXT_START: u64 = 0x1000;
const TEXT_END: u64 = 0x36a2_33c;
/// Bytes of the `rbx` object the handler reads (`rbx+0x00..rbx+0xb68`).
const OBJECT_SPAN: usize = 0xb68;
/// Bytes of the argument object read (`[rsi]`).
const ARG_SPAN: usize = 8;
/// Bytes of the stack read (`rsp+0x00..rsp+0x100`), covering both returns.
const STACK_SPAN: usize = 0x100;

/// A candidate repair: the bit-35 twin of the bad pointer, the vtable found
/// at the twin, and whether bit 35 was cleared in the bad value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Repair {
    twin: u64,
    vtable: u64,
    bit35_was_clear: bool,
}

/// Chooses the bit-35 twin of `bad` when `vtable` accepts the twin. `vtable`
/// takes the twin's address and returns the vtable it starts with, or `None`.
fn repair_candidate_with(bad: u64, vtable: impl FnOnce(u64) -> Option<u64>) -> Option<Repair> {
    if bad < MIN_VALID_ADDRESS {
        return None;
    }
    let twin = bad ^ BIT35;
    if twin < MIN_VALID_ADDRESS {
        return None;
    }
    let vtable = vtable(twin)?;
    Some(Repair { twin, vtable, bit35_was_clear: bad & BIT35 == 0 })
}

/// The vtable at `twin`, when the twin is readable and starts with a pointer
/// into the amdxc64 image at `base` whose `+0x18` slot lies in the driver's
/// code. Read-only.
fn twin_vtable(twin: u64, base: usize) -> Option<u64> {
    let vtable = read_qword(twin)?;
    if vtable & 0x7 != 0 {
        return None;
    }
    let base = base as u64;
    let image_end = base.checked_add(IMAGE_SIZE)?;
    if vtable < base || vtable.checked_add(DISPATCH_AT as u64)? > image_end {
        return None;
    }
    let called = read_qword(vtable.checked_add(CALL_AT as u64)?)?;
    if called < base.checked_add(TEXT_START)? || called >= base.checked_add(TEXT_END)? {
        return None;
    }
    Some(vtable)
}

fn repair_candidate(bad: u64, base: usize) -> Option<Repair> {
    repair_candidate_with(bad, |twin| twin_vtable(twin, base))
}

/// Whether the `expected.len()` bytes at `at` are readable and equal `expected`.
fn bytes_are(at: u64, expected: &[u8]) -> bool {
    if !readable_range(at, expected.len()) {
        return false;
    }
    // SAFETY: `readable_range` confirmed the bytes at `at` are committed and
    // readable.
    let bytes = unsafe { std::slice::from_raw_parts(at as *const u8, expected.len()) };
    bytes == expected
}

/// The loaded image base of amdxc64 for `rip`, when `rip` is exactly
/// `base + SITE`, `base` is 64 KiB-aligned like every loaded image, the bytes
/// at `rip` are the faulting instruction's and those at the function's entry
/// are its prologue. Read-only.
fn module_base(rip: usize) -> Option<usize> {
    let base = rip.checked_sub(SITE)?;
    if base & 0xffff != 0 {
        return None;
    }
    if base.checked_add(SITE)? != rip || !bytes_are(rip as u64, &SITE_BYTES) {
        return None;
    }
    let entry = base.checked_add(PROLOGUE)?;
    if !bytes_are(entry as u64, &PROLOGUE_BYTES) {
        return None;
    }
    Some(base)
}

/// The exact frame shape of the Reset sub-object read fault
/// (`amdxc64+0x46d217`): returns `(rbx, bad)` when every register, stack slot
/// and object field matches the crash. Read-only.
fn fault_shape(context: &CONTEXT, base: usize) -> Option<(u64, u64)> {
    let rbx = context.Rbx;
    let rsi = context.Rsi;
    let bad = context.Rcx;
    let base = base as u64;
    if rbx & 0x7 != 0 || rsi & 0x7 != 0 || bad < MIN_VALID_ADDRESS || context.Rdx != rsi {
        return None;
    }
    if !readable_range(rbx, OBJECT_SPAN) || !readable_range(rsi, ARG_SPAN) {
        return None;
    }
    if read_qword(rbx)? != base.checked_add(OBJECT_VTABLE as u64)? {
        return None;
    }
    if read_qword(rbx.checked_add(CURSOR_AT as u64)?)? != bad {
        return None;
    }
    if read_qword(rsi)? != base.checked_add(ARG_VTABLE as u64)? {
        return None;
    }
    let rsp = context.Rsp;
    if rsp & 0x7 != 0 || !readable_range(rsp, STACK_SPAN) {
        return None;
    }
    if read_qword(rsp.checked_add(0x28)?)? != base.checked_add(CALLER_RETURN as u64)? {
        return None;
    }
    if read_qword(rsp.checked_add(0xf8)?)? != base.checked_add(OUTER_RETURN as u64)? {
        return None;
    }
    Some((rbx, bad))
}

/// The repaired Reset sub-object details, after the shape and candidate checks.
struct FaultFix {
    rbx: u64,
    bad: u64,
    repair: Repair,
}

impl FaultFix {
    /// Puts the twin back into the object's sub-object pointer and into `rcx`;
    /// the caller then resumes the same instruction with `Rip` unchanged.
    fn apply(&self, context: &mut CONTEXT) {
        // SAFETY: `fault_fix_with` confirmed `rbx+0xb60` is 8 bytes of
        // committed writable memory.
        unsafe {
            (self.rbx.wrapping_add(CURSOR_AT as u64) as *mut u64).write_unaligned(self.repair.twin);
        }
        context.Rcx = self.repair.twin;
    }
}

fn fault_fix_with(
    context: &CONTEXT,
    base: usize,
    faulted: u64,
    candidate: impl FnOnce(u64) -> Option<Repair>,
) -> Option<FaultFix> {
    let (rbx, bad) = fault_shape(context, base)?;
    if faulted != bad {
        return None;
    }
    let repair = candidate(bad)?;
    if !writable_range(rbx.checked_add(CURSOR_AT as u64)?, 8) {
        return None;
    }
    Some(FaultFix { rbx, bad, repair })
}

fn fault_fix(context: &CONTEXT, base: usize, faulted: u64) -> Option<FaultFix> {
    fault_fix_with(context, base, faulted, |bad| repair_candidate(bad, base))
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

/// Takes one repair from `counter` when fewer than `cap` were made before:
/// returns the repair's number, counting from 1, or `None` at the cap.
fn claim_repair_with(counter: &AtomicU32, cap: u32) -> Option<u32> {
    loop {
        let done = counter.load(Ordering::Relaxed);
        if done >= cap {
            return None;
        }
        if counter
            .compare_exchange_weak(done, done.saturating_add(1), Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
        {
            return Some(done.saturating_add(1));
        }
    }
}

unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched; the handler
    // reads only validated memory and changes the context only for its site.
    unsafe { handle(info) }
}

/// Puts the twin in the object's sub-object pointer and in `rcx` and resumes
/// the same instruction. Returns `CONTINUE_SEARCH` when anything does not
/// match.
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
    // Only reads take this path; writes and execute faults go on to the crash report.
    if record.ExceptionInformation[0] != 0 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let rip = context.Rip as usize;
    let Some(base) = module_base(rip) else {
        return EXCEPTION_CONTINUE_SEARCH;
    };
    let faulted = record.ExceptionInformation[1] as u64;
    let Some(fix) = fault_fix(context, base, faulted) else {
        return EXCEPTION_CONTINUE_SEARCH;
    };
    let Some(n) = claim_repair_with(&REPAIRED, REPAIR_CAP) else {
        if !CAP_SAID.swap(true, Ordering::Relaxed) {
            larp_core::deferred_log::log(format_args!(
                "amdxc64 bit35: repair cap of {REPAIR_CAP} reached at amdxc64+{:#x}, fault goes on",
                rip.wrapping_sub(base)
            ));
        }
        return EXCEPTION_CONTINUE_SEARCH;
    };
    fix.apply(context);
    if n <= 8 || n.is_power_of_two() {
        larp_core::deferred_log::log(format_args!(
            "amdxc64 bit35: repaired Reset sub-object pointer at amdxc64+{:#x} ({n}/{REPAIR_CAP}): tid={} bad={:#x} twin={:#x} bit35_was_{} vt={:#x} object={:#x} delta={:#x}",
            rip.wrapping_sub(base),
            unsafe { GetCurrentThreadId() },
            fix.bad,
            fix.repair.twin,
            if fix.repair.bit35_was_clear { "clear" } else { "set" },
            fix.repair.vtable,
            fix.rbx,
            fix.repair.twin.wrapping_sub(fix.rbx),
        ));
    }
    EXCEPTION_CONTINUE_EXECUTION
}

/// Registers the amdxc64 bit-35 repair handler, unless
/// `LARP_AMDX64_BIT35_GUARD=0`. amdxc64 loads with the D3D12 device after
/// startup: the handler locates and validates its code on the first fault.
pub fn install() {
    const WITHOUT: &str = "a Reset sub-object pointer that gained bit 35 keeps ending the run at amdxc64+0x46d217";
    if larp_core::switch::asked(SWITCH) == Some(false) {
        tracing::info!("amdxc64 bit35: the driver's code and faults stay as they are ({SWITCH}=0); {WITHOUT}");
        return;
    }
    let _lock = INSTALL_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if INSTALLED.load(Ordering::Acquire) {
        tracing::debug!("amdxc64 bit35: guard already in place");
        return;
    }
    // SAFETY: the handler reads only validated memory and changes the
    // context only for its one site.
    if unsafe { AddVectoredExceptionHandler(1, Some(on_fault)) }.is_null() {
        tracing::warn!("amdxc64 bit35: the system did not register the exception handler; {WITHOUT}");
        return;
    }
    INSTALLED.store(true, Ordering::Release);
    tracing::info!("hook: amdxc64 bit-35 Reset sub-object pointer repair placed (amdxc64+{SITE:#x}, checked at the first fault)");
}

#[cfg(test)]
mod tests {
    use std::ffi::c_void;
    use std::ptr::null;

    use windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD;
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, VirtualAlloc, VirtualFree,
        VirtualProtect,
    };

    use super::*;

    /// The crash's corrupt pointer `0x8b81043b20`, its bit-35 twin
    /// `0x8381043b20` (the sub-object `rbx+0x2300`), the owning object
    /// `rbx = 0x8381041820` and the image base.
    const CRASH_BAD: u64 = 0x8_B810_43B20;
    const CRASH_TWIN: u64 = 0x8_3810_43B20;
    const CRASH_OBJECT: u64 = 0x8_3810_41820;
    const CRASH_BASE: usize = 0x7FFA_6D2A_0000;

    /// A 16-byte aligned byte buffer for frames that need alignment.
    #[repr(align(16))]
    struct Aligned<const N: usize>([u8; N]);

    fn put_q(buf: &mut [u8], at: usize, value: u64) {
        buf[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    /// A page-aligned committed region from `VirtualAlloc`, released on drop.
    struct Region {
        at: *mut c_void,
        len: usize,
    }

    impl Region {
        fn new(len: usize, protect: u32) -> Self {
            // SAFETY: a fresh anonymous allocation; null, which fails the
            // test, is the only failure.
            let at = unsafe { VirtualAlloc(null(), len, MEM_COMMIT | MEM_RESERVE, protect) };
            assert!(!at.is_null(), "VirtualAlloc of {len} bytes failed");
            Self { at, len }
        }

        fn addr(&self) -> u64 {
            self.at as u64
        }

        fn ptr(&self) -> *mut u8 {
            self.at as *mut u8
        }

        fn put(&self, at: usize, bytes: &[u8]) {
            // SAFETY: callers write only inside the region, which is committed
            // and writable, and `at + bytes.len()` stays within `len`.
            assert!(at + bytes.len() <= self.len);
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.ptr().add(at), bytes.len()) };
        }

        fn put_q(&self, at: usize, value: u64) {
            self.put(at, &value.to_le_bytes());
        }

        fn protect(&self, protect: u32) {
            let mut old = 0u32;
            // SAFETY: the region is ours, and `old` is valid storage for the
            // previous protection.
            let ok = unsafe { VirtualProtect(self.at, self.len, protect, &mut old) };
            assert!(ok != 0, "VirtualProtect of {} bytes failed", self.len);
        }
    }

    impl Drop for Region {
        fn drop(&mut self) {
            // SAFETY: releases the allocation made in `new`, once.
            unsafe { VirtualFree(self.at, 0, MEM_RELEASE) };
        }
    }

    /// A stand-in amdxc64 image: a 64 KiB-aligned reservation of the image's
    /// size whose pages the test commits where the handler looks, holding the
    /// real site and entry bytes and the driver's vtables.
    struct FakeImage {
        at: *mut c_void,
    }

    impl FakeImage {
        const LEN: usize = IMAGE_SIZE as usize;

        fn new() -> Self {
            // SAFETY: an anonymous reservation with no access; null fails the
            // test.
            let at = unsafe { VirtualAlloc(null(), Self::LEN, MEM_RESERVE, PAGE_NOACCESS) };
            assert!(!at.is_null(), "VirtualAlloc reserve of {} bytes failed", Self::LEN);
            Self { at }
        }

        fn base(&self) -> usize {
            self.at as usize
        }

        /// Commits `[offset, offset + len)` inside the reservation, zeroed.
        fn commit(&self, offset: usize, len: usize, protect: u32) {
            // SAFETY: `offset..offset+len` lies inside the reservation made in
            // `new` and is page-aligned.
            let want = self.at.cast::<u8>().wrapping_add(offset).cast::<c_void>();
            let got = unsafe { VirtualAlloc(want, len, MEM_COMMIT, protect) };
            assert_eq!(got, want, "commit at image+{offset:#x} failed");
        }

        fn put(&self, offset: usize, bytes: &[u8]) {
            // SAFETY: callers write only inside committed pages of the
            // reservation.
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.at.cast::<u8>().add(offset), bytes.len()) };
        }

        fn put_q(&self, offset: usize, value: u64) {
            self.put(offset, &value.to_le_bytes());
        }
    }

    impl Drop for FakeImage {
        fn drop(&mut self) {
            // SAFETY: releases the reservation made in `new`, once.
            unsafe { VirtualFree(self.at, 0, MEM_RELEASE) };
        }
    }

    #[test]
    fn candidate_needs_a_readable_twin_with_a_driver_vtable() {
        let vtable = 0x7FFA_6D85_E8A8u64;
        assert_eq!(
            repair_candidate_with(CRASH_BAD, |twin| (twin == CRASH_TWIN).then_some(vtable)),
            Some(Repair { twin: CRASH_TWIN, vtable, bit35_was_clear: false })
        );
        assert_eq!(repair_candidate_with(CRASH_BAD, |_| None), None);
        assert_eq!(repair_candidate_with(0xffff, |_| Some(vtable)), None);
        // Bit 35 clear in the bad value: the twin sets it.
        assert_eq!(
            repair_candidate_with(CRASH_TWIN, |twin| (twin == CRASH_BAD).then_some(vtable)),
            Some(Repair { twin: CRASH_BAD, vtable, bit35_was_clear: true })
        );
    }

    #[test]
    fn a_pointer_without_a_driver_vtable_twin_is_not_a_candidate() {
        let buf = vec![0u8; 0x100];
        let at = buf.as_ptr() as u64;
        // A heap buffer is readable, but its first qword (zero) is no vtable
        // inside the image.
        assert!(readable_range(at, std::mem::size_of::<u64>()));
        assert_eq!(repair_candidate(at ^ BIT35, CRASH_BASE), None);
        assert_eq!(twin_vtable(at, CRASH_BASE), None);
    }

    #[test]
    fn twin_vtable_needs_a_driver_vtable_whose_slot_points_into_the_code() {
        let storage = Region::new(0x1000, PAGE_READWRITE);
        let twin = storage.addr();
        // A base under which the heap buffer lies inside the image's span.
        let base = (twin - 0x800) as usize;
        let vtable = twin + 0x100;
        storage.put_q(0, vtable);
        // Slot +0x18 must hold a code pointer; 0x3b5290 is in the driver's .text.
        storage.put_q(0x100 + CALL_AT, base as u64 + 0x3b_5290);
        assert_eq!(twin_vtable(twin, base), Some(vtable));

        // A twin that is not readable, or starts with nothing.
        assert_eq!(twin_vtable(0, base), None);
        assert_eq!(twin_vtable(MIN_VALID_ADDRESS / 2, base), None);
        storage.put_q(0, 0);
        assert_eq!(twin_vtable(twin, base), None);

        // A vtable below the image or past its end rejects without a read.
        storage.put_q(0, base as u64 - 8);
        assert_eq!(twin_vtable(twin, base), None);
        storage.put_q(0, base as u64 + IMAGE_SIZE - 0x10);
        assert_eq!(twin_vtable(twin, base), None);
        // A vtable that is not 8-aligned rejects.
        storage.put_q(0, vtable + 4);
        assert_eq!(twin_vtable(twin, base), None);
        storage.put_q(0, vtable);

        // The called slot must lie in the driver's code.
        for outside in [0, TEXT_START - 8, TEXT_END, TEXT_END + 0x1000] {
            storage.put_q(0x100 + CALL_AT, base as u64 + outside);
            assert_eq!(twin_vtable(twin, base), None, "slot at {outside:#x} must reject");
        }
        storage.put_q(0x100 + CALL_AT, base as u64 + TEXT_START);
        assert_eq!(twin_vtable(twin, base), Some(vtable));
    }

    #[test]
    fn module_base_is_found_only_at_the_expected_bytes() {
        // A 64 KiB-aligned region, as `VirtualAlloc` and every image base are.
        let image = Region::new(0x1000 + SITE + SITE_BYTES.len(), PAGE_READWRITE);
        let base = image.addr() as usize;
        assert_eq!(base & 0xffff, 0, "VirtualAlloc returns 64 KiB-aligned addresses");
        image.put(PROLOGUE, &PROLOGUE_BYTES);
        image.put(SITE, &SITE_BYTES);
        assert_eq!(module_base(base + SITE), Some(base));

        // A changed byte at the faulting site rejects.
        image.put(SITE + 7, &[SITE_BYTES[7] ^ 0x01]);
        assert_eq!(module_base(base + SITE), None);
        image.put(SITE + 7, &[SITE_BYTES[7]]);
        assert_eq!(module_base(base + SITE), Some(base));

        // A changed byte at the function's entry rejects.
        image.put(PROLOGUE + 3, &[PROLOGUE_BYTES[3] ^ 0x01]);
        assert_eq!(module_base(base + SITE), None);
        image.put(PROLOGUE + 3, &[PROLOGUE_BYTES[3]]);
        assert_eq!(module_base(base + SITE), Some(base));

        // The same bytes at a base that is not 64 KiB-aligned reject.
        image.put(0x1000 + PROLOGUE, &PROLOGUE_BYTES);
        image.put(0x1000 + SITE, &SITE_BYTES);
        assert_eq!(module_base(base + 0x1000 + SITE), None);

        // Another offset into the image, or an address below the site, rejects.
        assert_eq!(module_base(base + SITE + 1), None);
        assert_eq!(module_base(base + SITE + 8), None);
        assert_eq!(module_base(SITE - 1), None);
        assert_eq!(module_base(0), None);
    }

    /// The crash frame: the `rbx` object with its vtable and `+0xb60` slot,
    /// the argument object, the two return addresses and the registers.
    fn crash_context(stack: &mut [u8], object: &mut [u8], argument: &mut [u8], base: usize) -> CONTEXT {
        let rsp = stack.as_mut_ptr() as u64;
        let rbx = object.as_mut_ptr() as u64;
        let rsi = argument.as_mut_ptr() as u64;
        put_q(stack, 0x28, (base + CALLER_RETURN) as u64);
        put_q(stack, 0xf8, (base + OUTER_RETURN) as u64);
        put_q(object, 0, (base + OBJECT_VTABLE) as u64);
        put_q(object, CURSOR_AT, CRASH_BAD);
        put_q(argument, 0, (base + ARG_VTABLE) as u64);
        // SAFETY: a zeroed CONTEXT is valid storage; only the fields read are set.
        let mut context: CONTEXT = unsafe { std::mem::zeroed() };
        context.Rbx = rbx;
        context.Rcx = CRASH_BAD;
        context.Rdx = rsi;
        context.Rsi = rsi;
        context.Rsp = rsp;
        context.Rip = (base + SITE) as u64;
        context
    }

    #[test]
    fn fault_shape_accepts_the_crash_frame_and_rejects_changes() {
        assert_eq!(CRASH_TWIN, CRASH_OBJECT + 0x2300, "the recorded twin is the sub-object at rbx+0x2300");
        assert_eq!(CRASH_BAD, CRASH_TWIN | BIT35, "the recorded bad value is the twin with bit 35 set");
        let base = CRASH_BASE;
        let mut stack = Aligned([0u8; STACK_SPAN]);
        let mut object = Aligned([0u8; 0xb80]);
        let mut argument = Aligned([0u8; 0x10]);
        let mut context = crash_context(&mut stack.0, &mut object.0, &mut argument.0, base);
        let (rbx, rsi) = (context.Rbx, context.Rsi);
        assert_eq!(fault_shape(&context, base), Some((rbx, CRASH_BAD)));

        // Wrong or unaligned rbx.
        context.Rbx = rbx + 1;
        assert_eq!(fault_shape(&context, base), None);
        context.Rbx = 0;
        assert_eq!(fault_shape(&context, base), None);
        context.Rbx = rbx;

        // rcx must be the value the function loaded: it equals [rbx+0xb60].
        context.Rcx = CRASH_TWIN;
        assert_eq!(fault_shape(&context, base), None);
        context.Rcx = CRASH_BAD;

        // [rbx] must be the driver's vtable for this base.
        put_q(&mut object.0, 0, (base + OBJECT_VTABLE + 8) as u64);
        assert_eq!(fault_shape(&context, base), None);
        put_q(&mut object.0, 0, (base + OBJECT_VTABLE) as u64);

        // [rbx+0xb60] must equal rcx.
        put_q(&mut object.0, CURSOR_AT, CRASH_TWIN);
        assert_eq!(fault_shape(&context, base), None);
        put_q(&mut object.0, CURSOR_AT, CRASH_BAD);

        // rsi must be 8-aligned and rdx equal to it.
        context.Rsi = rsi + 4;
        assert_eq!(fault_shape(&context, base), None);
        context.Rsi = rsi;
        context.Rdx = rsi + 8;
        assert_eq!(fault_shape(&context, base), None);
        context.Rdx = rsi;
        context.Rsi = 0;
        assert_eq!(fault_shape(&context, base), None);
        context.Rsi = rsi;

        // [rsi] must be the argument's driver vtable.
        put_q(&mut argument.0, 0, (base + ARG_VTABLE + 0x1000) as u64);
        assert_eq!(fault_shape(&context, base), None);
        put_q(&mut argument.0, 0, (base + ARG_VTABLE) as u64);

        // Return address in 0x1a3d50 at [rsp+0x28].
        put_q(&mut stack.0, 0x28, (base + CALLER_RETURN + 1) as u64);
        assert_eq!(fault_shape(&context, base), None);
        put_q(&mut stack.0, 0x28, 0);
        assert_eq!(fault_shape(&context, base), None);
        put_q(&mut stack.0, 0x28, (base + CALLER_RETURN) as u64);

        // Return address in 0x1a3800 at [rsp+0xf8].
        put_q(&mut stack.0, 0xf8, (base + OUTER_RETURN + 1) as u64);
        assert_eq!(fault_shape(&context, base), None);
        put_q(&mut stack.0, 0xf8, 0);
        assert_eq!(fault_shape(&context, base), None);
        put_q(&mut stack.0, 0xf8, (base + OUTER_RETURN) as u64);
        assert_eq!(fault_shape(&context, base), Some((rbx, CRASH_BAD)));

        // An unaligned or unreadable rsp rejects.
        let rsp = context.Rsp;
        context.Rsp = rsp + 4;
        assert_eq!(fault_shape(&context, base), None);
        context.Rsp = 0;
        assert_eq!(fault_shape(&context, base), None);
        context.Rsp = rsp;

        // Another base makes the vtables and return addresses mismatch.
        assert_eq!(fault_shape(&context, base + 0x10000), None);

        // Through the real candidate check these frames hold no committed twin.
        assert!(fault_fix(&context, base, CRASH_BAD).is_none());
    }

    #[test]
    fn fault_fix_needs_a_committed_twin_and_applies_to_slot_and_rcx() {
        let base = CRASH_BASE;
        let mut stack = Aligned([0u8; STACK_SPAN]);
        let mut argument = Aligned([0u8; 0x10]);
        let objects = Region::new(0x1000, PAGE_READWRITE);
        let mut context = {
            // SAFETY: the region is 0x1000 committed writable bytes that live
            // until the end of the test.
            let object = unsafe { std::slice::from_raw_parts_mut(objects.ptr(), 0x1000) };
            crash_context(&mut stack.0, object, &mut argument.0, base)
        };
        let rbx = context.Rbx;
        let rsi = context.Rsi;
        let twin = objects.addr() + 0x800;
        let vtable = base as u64 + 0x5d00_0000;
        let repair = Repair { twin, vtable, bit35_was_clear: false };
        let candidate = |bad: u64| {
            assert_eq!(bad, CRASH_BAD);
            Some(repair)
        };

        // A slot on a read-only page is not written: the shape still holds.
        objects.protect(PAGE_READONLY);
        assert_eq!(fault_shape(&context, base), Some((rbx, CRASH_BAD)));
        assert!(fault_fix_with(&context, base, CRASH_BAD, candidate).is_none());
        objects.protect(PAGE_READWRITE);

        let fix = fault_fix_with(&context, base, CRASH_BAD, candidate).expect("the crash frame with a candidate");
        // The fault address must be rcx itself.
        assert!(fault_fix_with(&context, base, CRASH_BAD + 4, candidate).is_none());
        // No twin (candidate refuses) rejects.
        assert!(fault_fix_with(&context, base, CRASH_BAD, |_| None).is_none());

        // Applying writes the twin back into [rbx+0xb60] and rcx; rip stays.
        let rip = context.Rip;
        fix.apply(&mut context);
        assert_eq!(context.Rcx, twin);
        assert_eq!(context.Rip, rip, "Rip must stay at the faulting instruction");
        assert_eq!(read_qword(rbx + CURSOR_AT as u64), Some(twin));
        assert_eq!(context.Rbx, rbx);
        assert_eq!(context.Rsi, rsi);
        assert_eq!(context.Rdx, rsi);
        assert_eq!(read_qword(rbx), Some(base as u64 + OBJECT_VTABLE as u64));
    }

    #[test]
    fn repairs_stop_at_the_cap() {
        let counter = AtomicU32::new(0);
        assert_eq!(claim_repair_with(&counter, 3), Some(1));
        assert_eq!(claim_repair_with(&counter, 3), Some(2));
        assert_eq!(claim_repair_with(&counter, 3), Some(3));
        assert_eq!(claim_repair_with(&counter, 3), None);
        assert_eq!(claim_repair_with(&counter, 3), None);
        assert_eq!(counter.load(Ordering::Relaxed), 3, "a refused repair does not count");
        let spent = AtomicU32::new(REPAIR_CAP);
        assert_eq!(claim_repair_with(&spent, REPAIR_CAP), None);
        assert_eq!(spent.load(Ordering::Relaxed), REPAIR_CAP);
    }

    #[test]
    fn handler_repairs_only_the_matching_read_fault() {
        // A stand-in driver image and the crash's objects.
        let image = FakeImage::new();
        let base = image.base();
        assert_eq!(base & 0xffff, 0);
        image.commit(0, 0x46e000, PAGE_READWRITE);
        image.commit(0x5bc_e000, 0x7000, PAGE_READWRITE);
        image.put(PROLOGUE, &PROLOGUE_BYTES);
        image.put(SITE, &SITE_BYTES);
        // [rbx]'s vtable: slot +0x20 is the faulting function.
        image.put_q(OBJECT_VTABLE + DISPATCH_AT, base as u64 + PROLOGUE as u64);
        // [rsi]'s vtable, only compared by value.
        image.put_q(ARG_VTABLE, base as u64 + 0x3b_6640);
        // The twin's vtable: slot +0x18 points into the driver's code.
        let twin_vt = base as u64 + 0x5bc_f000;
        image.put_q(0x5bc_f000 + CALL_AT, base as u64 + 0x3b_5290);

        let stack = Region::new(0x1000, PAGE_READWRITE);
        let argument = Region::new(0x1000, PAGE_READWRITE);
        let objects = Region::new(0x3000, PAGE_READWRITE);
        let rbx = objects.addr();
        let twin = rbx + 0x2300;
        // The twin with bit 35 flipped: whichever way that bit falls for the
        // address the allocator returned.
        let bad = twin ^ BIT35;
        objects.put_q(0, base as u64 + OBJECT_VTABLE as u64);
        objects.put_q(CURSOR_AT, bad);
        objects.put_q(0x2300, twin_vt);
        argument.put_q(0, base as u64 + ARG_VTABLE as u64);
        stack.put_q(0x28, base as u64 + CALLER_RETURN as u64);
        stack.put_q(0xf8, base as u64 + OUTER_RETURN as u64);

        let mut context: CONTEXT = {
            // SAFETY: a zeroed CONTEXT is valid storage; the fields below are
            // the frame the crash left.
            unsafe { std::mem::zeroed() }
        };
        context.Rbx = rbx;
        context.Rcx = bad;
        context.Rdx = argument.addr();
        context.Rsi = argument.addr();
        context.Rsp = stack.addr();
        context.Rip = (base + SITE) as u64;

        let dispatch = |code: i32, kind: usize, address: u64, context: &mut CONTEXT| -> i32 {
            // SAFETY: a zeroed record is valid storage; the handler reads the
            // code, the parameter count and the first two parameters.
            let mut record: EXCEPTION_RECORD = unsafe { std::mem::zeroed() };
            record.ExceptionCode = code;
            record.NumberParameters = 2;
            record.ExceptionInformation[0] = kind;
            record.ExceptionInformation[1] = address as usize;
            let mut pointers = EXCEPTION_POINTERS { ExceptionRecord: &mut record, ContextRecord: context };
            // SAFETY: both pointers refer to live structures of this test.
            unsafe { handle(&mut pointers) }
        };

        // Other exception codes, write faults and other fault addresses go on.
        assert_eq!(dispatch(0x8000_0003u32 as i32, 0, bad, &mut context), EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(dispatch(EXCEPTION_ACCESS_VIOLATION, 1, bad, &mut context), EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(dispatch(EXCEPTION_ACCESS_VIOLATION, 8, bad, &mut context), EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(dispatch(EXCEPTION_ACCESS_VIOLATION, 0, bad + 0x10, &mut context), EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(read_qword(rbx + CURSOR_AT as u64), Some(bad), "a refused fault changes nothing");
        assert_eq!(context.Rcx, bad);

        // The matching read fault: the twin goes into the slot and rcx.
        let before = REPAIRED.load(Ordering::Relaxed);
        assert_eq!(dispatch(EXCEPTION_ACCESS_VIOLATION, 0, bad, &mut context), EXCEPTION_CONTINUE_EXECUTION);
        assert_eq!(context.Rcx, twin);
        assert_eq!(context.Rip, (base + SITE) as u64, "Rip must stay at the faulting instruction");
        assert_eq!(read_qword(rbx + CURSOR_AT as u64), Some(twin));
        assert_eq!(context.Rbx, rbx);
        assert!(REPAIRED.load(Ordering::Relaxed) > before);

        // A second fault with the repaired slot no longer matches the frame.
        assert_eq!(dispatch(EXCEPTION_ACCESS_VIOLATION, 0, bad, &mut context), EXCEPTION_CONTINUE_SEARCH);

        // A twin whose vtable is not a driver vtable is left alone.
        let other = Region::new(0x3000, PAGE_READWRITE);
        // The twin's slot in `other` is zero: no vtable, so no repair.
        let second_twin = other.addr() + 0x2300;
        let other_bad = second_twin ^ BIT35;
        objects.put_q(CURSOR_AT, other_bad);
        context.Rcx = other_bad;
        assert_eq!(dispatch(EXCEPTION_ACCESS_VIOLATION, 0, other_bad, &mut context), EXCEPTION_CONTINUE_SEARCH);
        assert_eq!(context.Rcx, other_bad);
        assert_eq!(read_qword(rbx + CURSOR_AT as u64), Some(other_bad));
    }
}
