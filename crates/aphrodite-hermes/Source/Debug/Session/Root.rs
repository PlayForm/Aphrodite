//! The root of the most recently seen session's tree.
//!
//! The debug toggle is root-scoped, and the tool that flips it carries no
//! session id - so the root has to be derived from the last session seen. This
//! is the derivation, kept separate from the write so the tool can report the
//! resolved root without touching a file.

use std::sync::Mutex;

use crate::Debug::{Chain, Session::Current::Static as Current};

/// Resolve the most recently seen session's ROOT id.
///
/// Returns an empty string when no session has been recorded yet, which the
/// toggle reports as "no session context" rather than inventing a root.
///
/// The `Current::Static` guard is scoped to the clone, not held across the walk:
/// the walk takes `Chain::Parent::Static`, and holding one process-global guard
/// while acquiring another is how a lock-order inversion is born.
///
/// Fail-open: a wedged slot reports NO root instead of blocking. The toggle's
/// own caller (`Session::Set::Fn`) falls back to `Last::Fn` - the persisted
/// id - so the degraded answer is still a usable session, never a parked hook.
///
/// Dev-only: the only caller is the `aphrodite_debug` tool, gated behind
/// `debug_assertions` so release dylibs register exactly the 13 production
/// tools.
pub(crate) fn Fn() -> String {
	let Recent = aphrodite::Runtime::Sync::Bounded::Fn(Current.get_or_init(|| Mutex::new(String::new())))
		.map(|Guard| Guard.clone())
		.unwrap_or_default();

	Recent
		.is_empty()
		.then(String::new)
		.unwrap_or_else(|| Chain::Fn(&Recent).last().cloned().unwrap_or_else(|| Recent.clone()))
}
