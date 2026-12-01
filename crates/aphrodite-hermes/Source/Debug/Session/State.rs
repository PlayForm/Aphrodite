//! The in-process record of the current turn's session.
//!
//! Updated only by `Record::Fn::Fn` - i.e. the `pre_llm_call` hook - never by a
//! transform hook. That distinction matters: a subagent's tool result arriving
//! mid-turn must not redirect the debug toggle away from the turn's session.

use std::sync::{Mutex, OnceLock};

/// The most recently seen session id, updated ONLY by `Record::Fn::Fn` -
/// i.e. the `pre_llm_call` hook (turn_context.py threads session_id through
/// it). The `aphrodite_debug` tool has no session in its args: it toggles
/// whatever session the current LLM turn belongs to, so the flag must track
/// the turn's session, NOT whichever transform hook fired last (subagent
/// results could otherwise redirect the toggle to the wrong root).
///
/// Acquired with a BOUNDED lock (`Sync::Bounded::Fn`) on every site: it is
/// written on every `pre_llm_call` and read by hooks Hermes gives no session id,
/// so an abandoned worker holding it would park the next turn. Every reader has
/// a fail-open answer (`Last`/`Root` fall back to the `session.current` file; a
/// wedged write is skipped and recovered from that same file).
pub(crate) static Current:OnceLock<Mutex<String>> = OnceLock::new();
