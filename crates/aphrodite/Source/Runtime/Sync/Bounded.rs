//! `Bounded`: acquire a mutex within a wall-clock deadline, or give up.
//!
//! Implementation detail: `Deadline` (constant) used only by `Retry` and `Fn`; `Retry` (constant) used only by `Fn`.

use std::{
	sync::{Mutex, MutexGuard, TryLockError},
	time::{Duration, Instant},
};

/// Wall-clock budget for one bounded acquisition: long enough to absorb ordinary
/// contention (a hook finishing its own state mutation), short enough that a
/// wedged lock costs a hook nothing close to its timeout.
const Deadline:Duration = Duration::from_millis(100);

/// Sleep between `try_lock` attempts.
///
/// Kept as a duration, not an iteration count: a 2ms sleep overshoots to ~6ms on
/// macOS, so "50 tries" silently becomes a much longer bound than the spec's
/// ~100ms. The deadline above is the contract; this is only the polling rate.
const Retry:Duration = Duration::from_millis(2);

/// Acquire `Lock` within [`Deadline`], or return `None` when it is wedged.
///
/// `None` is a DEGRADE signal, never a retry signal. Every caller must answer
/// with a documented fail-open value: a debug/telemetry write may be skipped, a
/// registry lookup may fall back to a throwaway state, a chain walk may treat the
/// session as its own root. Blocking instead is the gateway hang this exists to
/// prevent.
///
/// Poison is recovered (`PoisonError::into_inner`), matching the plain
/// `.lock().unwrap_or_else(PoisonError::into_inner)` sites this replaces: a panic
/// in one call must not wedge every later call.
pub fn Fn<T>(Lock:&Mutex<T>) -> Option<MutexGuard<'_, T>> {
	let Expiry = Instant::now() + Deadline;

	loop {
		match Lock.try_lock() {
			Ok(Guard) => return Some(Guard),
			Err(TryLockError::Poisoned(Poisoned)) => return Some(Poisoned.into_inner()),
			Err(TryLockError::WouldBlock) => {
				match Instant::now() >= Expiry {
					true => return None,
					false => std::thread::sleep(Retry),
				}
			},
		}
	}
}
