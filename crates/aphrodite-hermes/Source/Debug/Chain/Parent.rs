//! The learned session -> parent edges.
//!
//! A process-global map, because the parent link arrives exactly once per
//! session (through `pre_llm_call`) and later calls must be able to walk it
//! from any thread.

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
};

/// session_id -> parent_session_id map, learned from `pre_llm_call` kwargs.
/// Bounded: a session records its parent exactly once; the map only grows
/// with the number of distinct sessions, which is small per process.
///
/// Acquired with a BOUNDED lock (`Sync::Bounded::Fn`) on every acquisition site:
/// the map is process-global and read on every `pre_llm_call`, so an abandoned
/// worker holding it would park every later turn. A wedged map degrades to
/// "this session is its own root", never to a blocked hook.
pub(crate) static Static:OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
