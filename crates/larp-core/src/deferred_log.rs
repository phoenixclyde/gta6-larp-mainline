//! Log lines written from an exception handler, printed on a thread of
//! their own (T-333).
//!
//! A handler runs on the thread that faulted, which may hold the heap, the
//! loader lock or the stderr lock; formatting and printing a `tracing`
//! event there can wait on any of them (T-330 was a `OnceLock` in the crash
//! handler). [`log`] formats into a stack buffer with core formatting only
//! (no allocation) and hands the bytes to the reporter thread started by
//! [`install`]. Without an installed reporter (tests, tools) it logs
//! directly, as before.

use std::cell::UnsafeCell;
use std::fmt;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};

const SLOTS: usize = 8;
const MAX: usize = 512;
const FREE: u8 = 0;
const FILLING: u8 = 1;
const READY: u8 = 2;

struct Slot {
    state: AtomicU8,
    /// (length, bytes) of the line; valid while the slot is READY.
    text: UnsafeCell<(usize, [u8; MAX])>,
}

// SAFETY: one thread at a time touches a slot's payload: a producer claims
// it FREE->FILLING and publishes FILLING->READY; the reporter claims a
// READY slot READY->FILLING and releases it FILLING->FREE.
unsafe impl Sync for Slot {}

impl Slot {
    const EMPTY: Slot = Slot {
        state: AtomicU8::new(FREE),
        text: UnsafeCell::new((0, [0; MAX])),
    };
}

static RING: [Slot; SLOTS] = [const { Slot::EMPTY }; SLOTS];
static REPORTER: OnceLock<std::thread::Thread> = OnceLock::new();
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Starts the reporter thread; call once during start-up, before handlers
/// that may call [`log`] are registered.
pub fn install() {
    if REPORTER.get().is_some() {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("larp-deferred-log".into())
        .spawn(|| loop {
            std::thread::park();
            drain();
        });
    if let Ok(handle) = spawned {
        let _ = REPORTER.set(handle.thread().clone());
    }
}

/// Writes one log line (a `tracing::warn!` event) without taking a lock in
/// the calling thread. Only the message text is kept: values to report go
/// into the message; named tracing fields are not kept.
pub fn log(args: fmt::Arguments<'_>) {
    if REPORTER.get().is_none() {
        tracing::warn!("{args}");
        return;
    }
    struct Buf {
        bytes: [u8; MAX],
        len: usize,
    }
    impl fmt::Write for Buf {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let room = self.bytes.len() - self.len;
            let mut take = s.len().min(room);
            while take > 0 && !s.is_char_boundary(take) {
                take -= 1;
            }
            self.bytes[self.len..self.len + take].copy_from_slice(&s.as_bytes()[..take]);
            self.len += take;
            if take < s.len() { Err(fmt::Error) } else { Ok(()) }
        }
    }
    let mut buf = Buf { bytes: [0; MAX], len: 0 };
    // Truncation is fine: a line longer than MAX is cut and kept.
    let _ = fmt::write(&mut buf, args);
    push(&buf.bytes[..buf.len]);
}

fn push(bytes: &[u8]) -> bool {
    let Some(reporter) = REPORTER.get() else {
        return false;
    };
    let bytes = &bytes[..bytes.len().min(MAX)];
    for slot in &RING {
        if slot
            .state
            .compare_exchange(FREE, FILLING, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            continue;
        }
        // SAFETY: the slot is ours until READY is stored.
        unsafe {
            let text = &mut *slot.text.get();
            text.0 = bytes.len();
            text.1[..bytes.len()].copy_from_slice(bytes);
        }
        slot.state.store(READY, Ordering::Release);
        reporter.unpark();
        return true;
    }
    DROPPED.fetch_add(1, Ordering::Relaxed);
    true
}

fn drain() {
    for slot in &RING {
        if slot
            .state
            .compare_exchange(READY, FILLING, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            continue;
        }
        // SAFETY: a READY slot holds its bytes and is ours until FILLING->FREE.
        let text = unsafe {
            let text = &*slot.text.get();
            String::from_utf8_lossy(&text.1[..text.0]).into_owned()
        };
        tracing::warn!("{text}");
        slot.state.store(FREE, Ordering::Release);
    }
    let dropped = DROPPED.swap(0, Ordering::Relaxed);
    if dropped != 0 {
        tracing::warn!("{dropped} handler log line(s) were not shown (the reporter was busy)");
    }
}

/// Slots the reporter has not released yet (tests).
#[cfg(test)]
pub(crate) fn busy() -> usize {
    RING.iter().filter(|s| s.state.load(Ordering::Acquire) != FREE).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handler_log_line_is_formatted_and_drained() {
        install();
        log(format_args!("deferred log test: at={:#x} n={}", 0x1234usize, 7usize));
        let started = std::time::Instant::now();
        while busy() != 0 {
            assert!(started.elapsed() < std::time::Duration::from_secs(10), "reporter did not drain");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(DROPPED.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn a_line_longer_than_a_slot_is_kept_truncated() {
        install();
        let long = "x".repeat(MAX * 3);
        log(format_args!("start {long} end"));
        let started = std::time::Instant::now();
        while busy() != 0 {
            assert!(started.elapsed() < std::time::Duration::from_secs(10), "reporter did not drain");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(DROPPED.load(Ordering::Relaxed), 0);
    }
}
