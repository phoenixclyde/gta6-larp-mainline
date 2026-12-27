//! Optional per-thread Windows deadline timer. The title's blocking frame
//! events and the frame generation pacer's deadline waits reach it. Adapted
//! from vodka v0.9.0 timer ownership and deadline fallback; no adaptive flip
//! controller is introduced here.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, SYNCHRONIZATION_SYNCHRONIZE,
    SetWaitableTimer, TIMER_MODIFY_STATE, WaitForMultipleObjects, WaitForSingleObject,
};

/// An OS failure must not leave the frame waiting indefinitely.
const GUARD_MS: u32 = 10;

fn timer_request(wait: Duration) -> Option<(i64, u32)> {
    let ticks = i64::try_from(wait.as_nanos().div_ceil(100)).ok()?;
    let timeout = u32::try_from(wait.as_nanos().div_ceil(1_000_000)).ok()?.checked_add(GUARD_MS)?;
    (ticks != 0 && timeout != u32::MAX).then_some((-ticks, timeout))
}

thread_local! {
    // One unnamed auto-reset timer per calling thread. A shared handle
    // would let another thread re-arm an active frame's deadline.
    static TIMER: Option<OwnedHandle> = open();
}

pub(super) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        let on = larp_core::switch::exact_on("LARP_FRAME_WAITABLE_TIMER", "1");
        if on {
            tracing::info!("frame pacing: trying reusable per-thread Windows waitable timers");
        }
        on
    })
}

fn open() -> Option<OwnedHandle> {
    // SAFETY: unnamed auto-reset timer, default security, no shared state.
    let raw = unsafe {
        CreateWaitableTimerExW(
            std::ptr::null(), std::ptr::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
            TIMER_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
        )
    };
    if raw.is_null() {
        return None;
    }
    // SAFETY: the freshly created handle has exactly this owner and closes
    // when the thread-local value is destroyed.
    Some(unsafe { OwnedHandle::from_raw_handle(raw) })
}

fn arm_and_wait(deadline: Instant) {
    let result = TIMER.try_with(|timer| {
        let Some(timer) = timer else { return WAIT_FAILED };
        // Initialization or preemption may already have consumed the wait.
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return WAIT_OBJECT_0;
        }
        let Some((due, timeout)) = timer_request(left) else { return WAIT_FAILED };
        let handle = timer.as_raw_handle();
        // SAFETY: the timer handle is owned by this thread for the call;
        // SetWaitableTimer copies the relative due time, no repeat or APC.
        unsafe {
            if SetWaitableTimer(handle, &due, 0, None, std::ptr::null(), 0) == 0 {
                return WAIT_FAILED;
            }
            WaitForSingleObject(handle, timeout)
        }
    }).unwrap_or(WAIT_FAILED);
    if result == WAIT_TIMEOUT {
        static WARN: std::sync::Once = std::sync::Once::new();
        WARN.call_once(|| tracing::warn!("frame pacing: waitable timer guard timed out; using the remaining usual wait (said once)"));
    } else if result != WAIT_OBJECT_0 {
        static WARN: std::sync::Once = std::sync::Once::new();
        WARN.call_once(|| tracing::warn!("frame pacing: waitable timer unavailable or failed; using the remaining usual wait (said once)"));
    }
}

/// Wait on this thread's high-resolution timer for `deadline`, or for `wake`
/// to be signalled, whichever comes first: true when either ended the wait.
/// False when the timer is unavailable, cannot be armed or its guard fired:
/// the caller waits what is left its own way. `wake` is an auto-reset event
/// the caller owns, live for the call; `wake` is not consumed here beyond
/// what the wait itself does.
pub(crate) fn wait_until_or_wake(deadline: Instant, wake: *mut std::ffi::c_void) -> bool {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return true;
    }
    let Some((due, timeout)) = timer_request(left) else { return false };
    TIMER
        .try_with(|timer| {
            let Some(timer) = timer else { return false };
            let handles = [timer.as_raw_handle(), wake];
            // SAFETY: the timer handle is owned by this thread for the call
            // and `wake` by the caller; SetWaitableTimer copies the relative
            // due time, no repeat or APC.
            unsafe {
                if SetWaitableTimer(handles[0], &due, 0, None, std::ptr::null(), 0) == 0 {
                    return false;
                }
                let result = WaitForMultipleObjects(2, handles.as_ptr(), 0, timeout);
                result == WAIT_OBJECT_0 || result == WAIT_OBJECT_0 + 1
            }
        })
        .unwrap_or(false)
}

fn sleep_to(
    deadline: Instant,
    mut now: impl FnMut() -> Instant,
    timer: impl FnOnce(Instant),
    fallback: impl FnOnce(Duration),
) {
    if deadline <= now() {
        return;
    }
    timer(deadline);
    // After any failed arm, early wake or timeout, use only the remaining
    // original duration, not a second full wait.
    let left = deadline.saturating_duration_since(now());
    if !left.is_zero() {
        fallback(left);
    }
}

pub(super) fn sleep(wait: Duration) {
    // The caller preserves the Sleep(0) yield path. This guard also keeps
    // the fallback correct if another caller is added later.
    if wait.is_zero() {
        std::thread::sleep(wait);
        return;
    }
    let Some(deadline) = Instant::now().checked_add(wait) else {
        std::thread::sleep(wait);
        return;
    };
    sleep_to(deadline, Instant::now, arm_and_wait, std::thread::sleep);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn relative_timer_requests_round_up_and_are_finite() {
        assert_eq!(timer_request(Duration::ZERO), None);
        for (ns, ticks, ms) in [(1, -1, 11), (100, -1, 11), (101, -2, 11),
                                (1_000_000, -10_000, 11), (1_000_001, -10_001, 12)] {
            assert_eq!(timer_request(Duration::from_nanos(ns)), Some((ticks, ms)));
        }
        assert_eq!(timer_request(Duration::from_millis(u64::from(u32::MAX) - 10)), None);
        assert_eq!(timer_request(Duration::MAX), None);
    }

    #[test]
    fn early_or_failed_timer_waits_only_remaining_time_and_late_does_not_restart() {
        let start = Instant::now();
        let deadline = start + Duration::from_millis(8);
        for elapsed in [0, 3, 8, 10] {
            let time = Cell::new(start);
            let waited = Cell::new(None);
            sleep_to(deadline, || time.get(), |d| {
                assert_eq!(d, deadline);
                time.set(start + Duration::from_millis(elapsed));
            }, |left| waited.set(Some(left)));
            assert_eq!(waited.get(), (elapsed < 8).then(|| Duration::from_millis(8 - elapsed)));
        }
        sleep_to(deadline, || deadline, |_| panic!("already late"), |_| panic!("already late"));
    }

    /// OS wait component only, not a game benchmark. Run with
    /// cargo test -p larp-gpu --lib waitable_timer_jitter -- --ignored --nocapture --test-threads=1
    #[test]
    #[ignore = "timing on an idle native Windows device"]
    fn waitable_timer_jitter() {
        if TIMER.with(|timer| timer.is_none()) {
            eprintln!("SKIPPED: high-resolution timer unavailable");
            return;
        }
        fn measure(duration: Duration, reused: bool) -> (u128, u128, u128) {
            let mut overshoot = Vec::with_capacity(60);
            for _ in 0..60 {
                let began = Instant::now();
                if reused { sleep(duration); } else { std::thread::sleep(duration); }
                overshoot.push(began.elapsed().saturating_sub(duration).as_micros());
            }
            overshoot.sort_unstable();
            (overshoot[30], overshoot[56], overshoot[59])
        }
        for ms in [2, 8, 16] {
            for pair in 0..3 {
                let duration = Duration::from_millis(ms);
                let (old, new) = if pair % 2 == 0 {
                    (measure(duration, false), measure(duration, true))
                } else {
                    let new = measure(duration, true);
                    (measure(duration, false), new)
                };
                eprintln!("{ms} ms pair {pair}: overshoot us p50/p95/max std={old:?} reused={new:?}");
            }
        }
    }

    #[test]
    fn wait_until_or_wake_ends_on_the_wake_event_or_the_deadline() {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent};
        if TIMER.with(|timer| timer.is_none()) {
            return;
        }
        // SAFETY: unnamed auto-reset event owned by this test.
        let wake = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        assert!(!wake.is_null());
        // A wake signalled before the deadline ends the wait at once.
        let distant = Instant::now() + Duration::from_secs(5);
        // SAFETY: live event handle.
        unsafe { SetEvent(wake) };
        assert!(wait_until_or_wake(distant, wake));
        assert!(Instant::now() < distant);
        // With no wake, the timer ends the wait at the deadline.
        let due = Instant::now() + Duration::from_millis(5);
        assert!(wait_until_or_wake(due, wake));
        assert!(Instant::now() >= due);
        // A deadline already reached returns without waiting.
        assert!(wait_until_or_wake(Instant::now(), wake));
        // SAFETY: the test owns the handle and is done with it.
        unsafe { CloseHandle(wake) };
    }

    #[test]
    fn actual_timer_handles_are_reused_but_not_shared() {
        fn id() -> Option<usize> {
            TIMER.with(|timer| timer.as_ref().map(|t| t.as_raw_handle() as usize))
        }
        let here = id();
        assert_eq!(here, id());
        let other = std::thread::spawn(id).join().unwrap();
        if let (Some(a), Some(b)) = (here, other) {
            assert_ne!(a, b);
        }
    }
}
