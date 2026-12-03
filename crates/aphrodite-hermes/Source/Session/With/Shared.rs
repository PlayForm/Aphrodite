//! Run `f` against the session state under a bounded lock.

use aphrodite::Session::State::Struct as AphroditeState;

use crate::{
	Configuration::Template,
	Session::{
		Lock::{self, Outcome},
		Registry::{Fallback::Const as Fallback, Get},
	},
};

/// Run `f` against the session state under a bounded lock.
///
/// Compatibility shim for tools and tests that lack a `session_id`: resolves
/// `crate::Debug::Session::Last::Fn()` (fallback to the
/// [`Fallback`](crate::Session::Registry::Fallback::Const) key when empty) and
/// locks ONLY that session with the bounded lock. On a wedged lock it runs `f`
/// against a THROWAWAY clone of the config template so the call still returns
/// quickly - fail-open, never block; the mutation is discarded (the template
/// itself is never mutated, so future session seeds stay pristine). The discard
/// is the price of a tool call that has nothing better to do than answer; a
/// caller that needs to know whether its write landed uses `Session::Broadcast`
/// (which counts) or `With::Session::Fn` (which reports the wedged lock as `None`)
/// instead.
///
/// Torn-state contract (report 06 F12): `With::Shared::Fn` itself does not
/// `catch_unwind` - the panic guard lives one layer up, in
/// `Guard::Panic::Fn` at every call site that dispatches into this fn. If
/// `f` panics partway through a multi-step mutation, whatever partial state
/// existed at the panic point is what the next caller observes (the lock itself
/// is fine - poison is recovered via `into_inner` in `Lock::Fn`). Keep
/// multi-step mutations (e.g. `retain` then `push_front` in
/// `inline_store_put`) ordered so an interruption degrades to "entry missing"
/// rather than "duplicate entry".
pub(crate) fn Fn<T>(f:impl FnOnce(&mut AphroditeState) -> T) -> T {
	let Sid = crate::Debug::Session::Last::Fn();
	let Sid = match Sid.is_empty() {
		true => Fallback.to_string(),
		false => Sid,
	};
	let State = Get::Fn(&Sid);

	match Lock::Fn(&State) {
		Outcome::Enum::Held(mut Guard) => f(&mut Guard),
		// Wedged session lock: degrade on a throwaway clone rather than block.
		Outcome::Enum::Wedged => {
			let mut Scratch = Template::Fn().clone();
			f(&mut Scratch)
		},
	}
}
