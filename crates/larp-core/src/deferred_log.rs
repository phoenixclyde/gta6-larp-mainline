//! Log lines written from an exception handler, printed on a thread of
//! their own (T-333).
//!
//! A handler runs on the thread that faulted, which may hold the heap, the
//! loader lock or the stderr lock; formatting and printing a `tracing`
//! event there can wait on any of them (T-330 was a `OnceLock` in the crash
//! handler). [`log`] formats into a stack buffer with core formatting only
//! (no allocation) and hands the bytes to the reporter thread started by
//! [`install`]; [`defer`] hands over a job with a few words for work the
//! handler cannot do itself (walking the faulting stack, naming modules
//! through the loader, taking locks). Without an installed reporter (tests,
//! tools) both run here, as before.

use std::cell::UnsafeCell;
use std::fmt;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};

const SLOTS: usize = 8;
const MAX: usize = 512;
/// Machine words a [`defer`] job carries: a fault's registers and a short
/// stack walk.
pub const JOB_WORDS: usize = 48;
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

/// A deferred job, its words and how many of them are used; valid while
/// READY.
type Job = (fn(&[u64]), [u64; JOB_WORDS], usize);

struct JobSlot {
    state: AtomicU8,
    job: UnsafeCell<Option<Job>>,
}

// SAFETY: as for `Slot`: one thread at a time touches a slot's payload; a
// producer claims it FREE->FILLING and publishes FILLING->READY, the
// reporter claims a READY slot READY->FILLING and releases it FILLING->FREE.
unsafe impl Sync for JobSlot {}

impl JobSlot {
    const EMPTY: JobSlot = JobSlot {
        state: AtomicU8::new(FREE),
        job: UnsafeCell::new(None),
    };
}

static RING: [Slot; SLOTS] = [const { Slot::EMPTY }; SLOTS];
static JOBS: [JobSlot; SLOTS] = [const { JobSlot::EMPTY }; SLOTS];
static REPORTER: OnceLock<std::thread::Thread> = OnceLock::new();
static DROPPED: AtomicU64 = AtomicU64::new(0);
static JOBS_DROPPED: AtomicU64 = AtomicU64::new(0);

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
            run_jobs();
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

/// Runs `job` with `payload` on the reporter thread, for work a handler
/// cannot do itself: walking the faulting thread's stack, naming modules
/// through the loader, taking locks. Only the first [`JOB_WORDS`] words of
/// `payload` are carried. Without an installed reporter (tests, tools) `job`
/// runs here, as [`log`] logs here. A full ring drops the job and counts it.
pub fn defer(job: fn(&[u64]), payload: &[u64]) {
    let payload = &payload[..payload.len().min(JOB_WORDS)];
    let Some(reporter) = REPORTER.get() else {
        job(payload);
        return;
    };
    for slot in &JOBS {
        if slot
            .state
            .compare_exchange(FREE, FILLING, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            continue;
        }
        let mut words = [0u64; JOB_WORDS];
        words[..payload.len()].copy_from_slice(payload);
        // SAFETY: the slot is ours until READY is stored.
        unsafe {
            *slot.job.get() = Some((job, words, payload.len()));
        }
        slot.state.store(READY, Ordering::Release);
        reporter.unpark();
        return;
    }
    JOBS_DROPPED.fetch_add(1, Ordering::Relaxed);
}

fn run_jobs() {
    for slot in &JOBS {
        if slot
            .state
            .compare_exchange(READY, FILLING, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            continue;
        }
        // SAFETY: a READY slot holds its job and words and is ours until
        // FILLING->FREE.
        if let Some((job, words, count)) = unsafe { *slot.job.get() } {
            job(&words[..count]);
        }
        slot.state.store(FREE, Ordering::Release);
    }
    let dropped = JOBS_DROPPED.swap(0, Ordering::Relaxed);
    if dropped != 0 {
        tracing::warn!("{dropped} handler log job(s) were not shown (the reporter was busy)");
    }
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

/// Job slots the reporter has not released yet (tests).
#[cfg(test)]
pub(crate) fn jobs_busy() -> usize {
    JOBS.iter().filter(|s| s.state.load(Ordering::Acquire) != FREE).count()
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

    #[test]
    fn a_deferred_job_runs_with_its_words_on_the_reporter_thread() {
        use std::sync::OnceLock;
        use std::sync::atomic::{AtomicBool, AtomicU64};

        static CALLER: OnceLock<std::thread::ThreadId> = OnceLock::new();
        static SUM: AtomicU64 = AtomicU64::new(0);
        static ON_CALLER: AtomicBool = AtomicBool::new(true);
        fn job(words: &[u64]) {
            SUM.store(words.iter().sum(), Ordering::Relaxed);
            ON_CALLER.store(
                CALLER.get() == Some(&std::thread::current().id()),
                Ordering::Relaxed,
            );
        }

        install();
        let _ = CALLER.set(std::thread::current().id());
        defer(job, &[0x1000, 0x234]);
        let started = std::time::Instant::now();
        while jobs_busy() != 0 {
            assert!(started.elapsed() < std::time::Duration::from_secs(10), "reporter did not run the job");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(SUM.load(Ordering::Relaxed), 0x1234);
        assert!(!ON_CALLER.load(Ordering::Relaxed), "the job ran on the calling thread");
        assert_eq!(JOBS_DROPPED.load(Ordering::Relaxed), 0);
    }
}
