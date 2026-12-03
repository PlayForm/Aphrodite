//! The session-parent graph and the walk that flattens it into a chain.
//!
//! A debug toggle is scoped to a session TREE, not a session: Hermes spawns
//! subagents with their own ids but the same root, so the flag has to be found
//! by walking upward. This module owns both halves - the learned edges and the
//! bounded walk over them.
//!
//! The bounded upward walk over the session-parent graph.
//!
//! The walk is split in two on purpose. [`In::Fn`] is PURE over a supplied
//! map; [`Fn`] is the thin locking wrapper for callers that hold no guard. A
//! caller that already holds the `Parent::Static` guard can only reach the
//! non-locking half, because the locking half would re-acquire the same
//! non-reentrant `std::sync::Mutex` and block that thread forever - while
//! holding the process-global lock every other session's hook needs.

pub mod In;
pub mod Parent;

use std::{collections::HashMap, sync::Mutex};

use self::Parent::Static as Parent;

/// Walk session -> parent -> ... -> root through the process-global graph.
///
/// The locking wrapper, for callers that hold no guard of their own. The guard
/// is held across [`In::Fn`] only, which locks nothing; callers that already
/// hold it must call [`In::Fn`] directly instead of nesting this call.
///
/// Bounded (fail-open): a wedged graph (an abandoned worker holds it) answers
/// with the session as its OWN root instead of blocking the hook that asked. The
/// debug flag then resolves to that session's scoped flag - a degraded answer,
/// but a returned one. Never a parked turn.
pub(crate) fn Fn(Session:&str) -> Vec<String> {
	let Map = Parent.get_or_init(|| Mutex::new(HashMap::new()));

	match aphrodite::Runtime::Sync::Bounded::Fn(Map) {
		Some(Guard) => In::Fn(&Guard, Session),
		None => vec![Session.to_string()],
	}
}
