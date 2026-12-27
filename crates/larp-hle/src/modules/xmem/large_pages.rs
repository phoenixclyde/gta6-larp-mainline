//! 2 MiB pages for the title's large general-allocator blocks
//! ([`super::XMemAllocDefault`]): fewer TLB misses, at the cost of memory
//! that is locked in RAM and rounded up to 2 MiB. Off unless asked for
//! (`LARP_GUEST_LARGE_PAGES=1`, read once): no gain has been measured here.
//!
//! A block is rounded up to whole 2 MiB pages with its alignment padding, so
//! one of exactly 2 MiB becomes 4 MiB.
//!
//! Windows gives them only to a process whose token holds "Lock pages in
//! memory" (`SeLockMemoryPrivilege`): granted to the user in `secpol.msc`,
//! then a sign-out, and for an administrator's account the game started as
//! administrator (UAC takes it out of the ordinary token). Without it, or
//! once Windows has no 2 MiB of contiguous memory left, every block comes
//! from the ordinary heap as before.
//!
//! mimalloc's own large pages (the translator's memory) are a switch of its:
//! `MIMALLOC_ALLOW_LARGE_OS_PAGES=1`.
//!
//! Ported from larp-more-better v0.8.1 (`larp-core/src/large_pages.rs`,
//! GPL-3.0), less its host buffers, which nothing used.

use std::collections::HashSet;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, LUID, SetLastError};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::Memory::{
    GetLargePageMinimum, MEM_COMMIT, MEM_LARGE_PAGES, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// The large page of x86-64.
pub(super) const PAGE: usize = 2 << 20;

/// Our slabs' addresses, all multiples of [`PAGE`].
static SLABS: Mutex<Option<HashSet<usize>>> = Mutex::new(None);
/// Windows refused one: a fragmented machine is slow to say no, so it is
/// not asked again.
static REFUSED: AtomicBool = AtomicBool::new(false);
static TAKEN: AtomicU64 = AtomicU64::new(0);

/// `LARP_GUEST_LARGE_PAGES` says on.
fn said_on(value: Option<&str>) -> bool {
    value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes"))
}

/// Large pages are asked for and the process may have them.
fn allowed() -> bool {
    static ALLOWED: OnceLock<bool> = OnceLock::new();
    *ALLOWED.get_or_init(|| {
        if !said_on(std::env::var("LARP_GUEST_LARGE_PAGES").ok().as_deref()) {
            return false;
        }
        match lock_memory_privilege() {
            Ok(()) => true,
            Err(why) => {
                tracing::warn!("guest large pages: {why}; ordinary 4 KiB pages are used");
                false
            }
        }
    })
}

/// Turns "Lock pages in memory" on in the process's token.
fn lock_memory_privilege() -> Result<(), String> {
    // SAFETY: takes nothing.
    let page = unsafe { GetLargePageMinimum() };
    if page != PAGE {
        return Err(format!("this system's large pages are {page} bytes, not 2 MiB"));
    }
    let mut token: HANDLE = std::ptr::null_mut();
    let mut luid = LUID { LowPart: 0, HighPart: 0 };
    let name = windows_sys::w!("SeLockMemoryPrivilege");
    // SAFETY: the process's own token, closed below; out pointers ours; the
    // name ends in a nul.
    let error = unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return Err(format!("the process's token did not open ({})", std::io::Error::last_os_error()));
        }
        let mut error = 0;
        if LookupPrivilegeValueW(std::ptr::null(), name, &mut luid) == 0 {
            error = GetLastError();
        } else {
            let asked = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
            };
            // It succeeds without granting (`ERROR_NOT_ALL_ASSIGNED`): the
            // last error tells.
            SetLastError(0);
            AdjustTokenPrivileges(token, 0, &asked, 0, std::ptr::null_mut(), std::ptr::null_mut());
            error = error.max(GetLastError());
        }
        CloseHandle(token);
        error
    };
    if error == 0 {
        Ok(())
    } else {
        Err(format!("this process may not lock pages in memory (error {error}; grant it in secpol.msc)"))
    }
}

/// A zeroed block of at least `size` bytes in large pages; `None`: the
/// ordinary heap serves it.
pub(super) fn take(size: usize) -> Option<*mut c_void> {
    if !allowed() || REFUSED.load(Relaxed) {
        return None;
    }
    let size = size.checked_next_multiple_of(PAGE)?;
    // SAFETY: a fresh allocation at an address of the system's choice.
    let at = unsafe { VirtualAlloc(std::ptr::null(), size, MEM_RESERVE | MEM_COMMIT | MEM_LARGE_PAGES, PAGE_READWRITE) };
    if at.is_null() {
        let error = std::io::Error::last_os_error();
        if !REFUSED.swap(true, Relaxed) {
            tracing::warn!(%error, size, "guest large pages: refused; ordinary 4 KiB pages from here on");
        }
        return None;
    }
    keep(at);
    let taken = TAKEN.fetch_add(size as u64, Relaxed) + size as u64;
    // At the first, then each time the total passes a power of two.
    if (taken - size as u64).checked_ilog2() != taken.checked_ilog2() {
        tracing::info!(total_mb = taken >> 20, "guest large pages: taken so far");
    }
    Some(at)
}

fn keep(at: *mut c_void) {
    SLABS.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(at as usize);
}

/// Frees `address` if [`take`] gave it; false: it is the ordinary heap's.
pub(super) fn give_back(address: *mut c_void) -> bool {
    if !(address as usize).is_multiple_of(PAGE)
        || !SLABS.lock().unwrap_or_else(PoisonError::into_inner).as_mut().is_some_and(|slabs| slabs.remove(&(address as usize)))
    {
        return false;
    }
    // SAFETY: a whole allocation of ours, just taken off the list.
    unsafe { VirtualFree(address, 0, MEM_RELEASE) };
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::xmem::{XMemAllocDefault, XMemFreeDefault};

    #[test]
    fn off_unless_said_on() {
        for off in [None, Some(""), Some("0"), Some("off"), Some("auto"), Some("2")] {
            assert!(!said_on(off), "{off:?}");
        }
        for on in ["1", " On ", "TRUE", "yes"] {
            assert!(said_on(Some(on)), "{on:?}");
        }
    }

    #[test]
    fn a_slab_is_given_back_once_and_heap_blocks_are_not_ours() {
        // An ordinary allocation at a 2 MiB address stands in for a slab:
        // tests run without the privilege.
        // SAFETY: a fresh reservation, freed by `give_back`.
        let (whole, at) = unsafe {
            let whole = VirtualAlloc(std::ptr::null(), 2 * PAGE, MEM_RESERVE, PAGE_READWRITE);
            let at = (whole as usize).next_multiple_of(PAGE);
            VirtualFree(whole, 0, MEM_RELEASE);
            (whole, VirtualAlloc(at as *const c_void, PAGE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE))
        };
        assert!(!whole.is_null() && !at.is_null());
        assert!(!give_back(at), "not kept yet");
        keep(at);
        assert!(!give_back((at as usize + 16) as *mut c_void), "inside it");
        assert!(give_back(at));
        assert!(!give_back(at), "only once");
    }

    #[test]
    fn large_blocks_round_trip_whichever_pages_they_get() {
        // XMemAllocDefault counts in the global HEAP_BYTES: serialise with the
        // tests that snapshot it.
        let _guard = crate::modules::xmem::tests::heap_bytes_guard();
        // Alignments of 16 bytes, 2 MiB (the heap may return a 2 MiB address
        // that is not a slab) and 4 MiB.
        for align in [4u64, 21, 22] {
            let attributes = align << 24;
            let at = XMemAllocDefault(3 * PAGE + 5, attributes).cast::<u8>();
            assert!(!at.is_null());
            assert!((at as usize).is_multiple_of(1 << align));
            // SAFETY: a block of that many bytes.
            unsafe {
                at.write(0x5a);
                at.add(3 * PAGE + 4).write(0xa5);
                assert_eq!((at.read(), at.add(3 * PAGE + 4).read()), (0x5a, 0xa5));
            }
            XMemFreeDefault(at.cast(), attributes);
        }
    }
}
