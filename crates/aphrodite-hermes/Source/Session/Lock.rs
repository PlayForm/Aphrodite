//! Bounded lock acquisition and the named outcome it reports.
//!
//! The bounded lock: the one acquisition every session-state caller uses.
//!
//! This function is the guard `Maintain/SECURITY.md` names, and the reason the
//! gateway can no longer wedge. It must never be replaced by a plain
//! `Mutex::lock()` and its deadline must never be widened - a caller that
//! blocks here blocks a Hermes hook worker, which is exactly the failure this
//! bound exists to prevent.
//!
//! It answers with [`Outcome::Enum`] rather than `Option`, so "the lock is held
//! by an abandoned worker" is a named state a caller can count, report or
//! degrade from - never a bare `None` that means whatever the caller's own
//! `None` already meant.

pub mod Outcome;

use std::sync::{Arc, Mutex};

use aphrodite::Session::State::Struct as AphroditeState;

/// Bounded lock acquisition: try_lock in a loop bounded by a ~100ms
/// wall-clock deadline (the spec's "about 50 x 2ms" budget; a wall-clock
/// deadline keeps the bound precise despite platform sleep-granularity
/// overshoot - macOS sleeps ~6ms for a 2ms request).
///
/// Returns `Outcome::Enum::Wedged` when the mutex is still held at the deadline
/// (the gateway-hang root cause: Hermes' `plugins.hook_callback_timeout`
/// abandoned a worker that still held the old single global lock), so the
/// caller degrades fail-open instead of blocking past the hook timeout.
///
/// The deadline and the polling loop live in [`aphrodite::Runtime::Sync::Bounded::Fn`],
/// shared with the engine and the bridge's debug/registry locks: ONE bound, so a
/// later widening cannot reach one path and miss the others. This leaf's job is
/// only to name the outcome - `Held | Wedged` - which `Option` cannot, because a
/// sweep has to tell "could not look" from "looked, nothing to do".
///
/// Poison is recovered into a guard, not reported: a panic in one call must not
/// wedge every later call, and a session whose state survived the panic is more
/// useful readable than declared dead.
pub(crate) fn Fn<'a>(State:&'a Arc<Mutex<AphroditeState>>) -> Outcome::Enum<'a> {
	match aphrodite::Runtime::Sync::Bounded::Fn(State) {
		Some(Guard) => Outcome::Enum::Held(Guard),
		None => Outcome::Enum::Wedged,
	}
}
