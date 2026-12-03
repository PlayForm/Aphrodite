//! Run `f` against the given session's state under a BOUNDED lock.

use aphrodite::Session::State::Struct as AphroditeState;

use crate::Session::{
	Lock::{self, Outcome},
	Registry::Get,
};

/// Run `f` against the given session's state under a BOUNDED lock.
///
/// Resolves the per-session state for `sid` (gets-or-creates) and locks ONLY
/// that session's mutex - a heavy hook in one session can never block
/// another session's hooks. `None` means the session's lock is wedged by an
/// abandoned worker; the caller MUST degrade fail-open (never block).
///
/// The callers outside this partition (`Hook::Call::Dispatch`) name this leaf
/// as `Session::With::Session::Fn`.
pub(crate) fn Fn<T>(sid:&str, f:impl FnOnce(&mut AphroditeState) -> T) -> Option<T> {
	let State = Get::Fn(sid);

	match Lock::Fn(&State) {
		Outcome::Enum::Held(mut Guard) => Some(f(&mut Guard)),
		Outcome::Enum::Wedged => None,
	}
}
