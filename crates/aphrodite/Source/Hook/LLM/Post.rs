//! The post-LLM-call hook.

use crate::Session::State::Struct as AphroditeState;

/// Post-LLM call hook - archive turn.
///
/// Archives the largest marker recorded this turn into `Turn::Index` before
/// advancing the turn counter (report 06 F11/T13/F13) - previously `ArchiveTurn`
/// was never called from any hook, so `Turn::Index` stayed empty forever and
/// `aphrodite_diff` always returned zero turns despite compressions happening
/// every turn.
///
/// The largest marker wins because the last recorded one is usually the least
/// informative (a tiny confirm echo) while the largest carries the most content
/// for the index; ties keep the later-recorded entry. Its hash, summary and size
/// are copied out BEFORE the archive call, so the borrow of `Marker::Recent` ends
/// before the mutable borrow of the session begins.
pub fn Fn(State:&mut AphroditeState) -> serde_json::Value {
	let Span = tracing::info_span!(
		"hook.post_llm",
		turn = State.Turn.Counter,
		archived = tracing::field::Empty,
		archived_size = tracing::field::Empty,
	);
	let _Entered = Span.enter();

	let Largest = State
		.Marker
		.Recent
		.iter()
		.filter(|Marker| Marker.Turn == State.Turn.Counter)
		.max_by_key(|Marker| Marker.Size);
	// Outcome first, while the borrow is still live: whether this turn had
	// anything worth indexing, and how big it was.
	Span.record("archived", Largest.is_some());
	Span.record("archived_size", Largest.map(|Marker| Marker.Size).unwrap_or(0));

	let Archive = Largest.map(|Marker| (Marker.hash.clone(), Marker.Preview.clone(), Marker.Size));
	Archive.into_iter().for_each(|(Hash, Summary, Size)| {
		crate::Session::Archive::Fn(&mut State.Turn, &Hash, &Summary, Size);
	});

	crate::Session::Turn::Advance::Fn(&mut State.Turn);
	// P3/T9: purge expired ephemeral nudges AFTER advancing the turn, so a
	// one-shot pushed during turn N renders in turn N+1's context exactly once
	// and is gone by turn N+2.
	crate::Context::Flow::Nudge::Purge::Fn(State);
	// Poll-worker: expire stale tasks (not polled in >STALE_TURN_AGE turns) and
	// drop completed/failed tasks older than 16 turns.
	crate::Runtime::Poll::Expire::Fn(State);

	serde_json::json!({ "status": "ok", "turn": State.Turn.Counter })
}
