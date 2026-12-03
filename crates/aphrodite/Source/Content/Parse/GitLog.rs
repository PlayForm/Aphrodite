//! `git log` record parsing - a record-boundary state machine.
//!
//! A log is a sequence of records that each open with a `commit <hash>` header. The
//! subject of a record is the first line after its headers that carries text - and the
//! search for it must stop at the next `commit` header, because a commit with an empty
//! message has no subject and inheriting the next commit's subject names the wrong
//! change in a preview whose whole content is its two endpoints.
//!
//! Drive the record machine over a log and aggregate the records.

use crate::Content::{
	Input::Struct as Input,
	Parse::{
		Classify::GitLog::Fn as Event,
		Flush::GitLog::Fn as Flush,
		State::GitLog::Enum as State,
		Transition::GitLog::Fn as Transition,
	},
};
use crate::Content::Summary::GitLog::Struct as Summary;

/// Parse a `git log` dump into its commit count and its two endpoints.
///
/// The events are fed in input order and each completed record is folded into the
/// summary, which retains only the first and the last - so the memory this holds is two
/// records regardless of how long the log is. The flush at the end closes the last
/// record, which is the only boundary the per-event flush cannot see. It is not a
/// graph: nothing about ancestry is read.
pub(crate) fn Fn(Inp:&Input<'_>) -> Summary {
	let mut State = State::Outside;
	let mut Summary = Summary::new();

	Inp.raw
		.lines()
		.map(Event)
		.filter_map(|Event| Transition(&mut State, &Event))
		.for_each(|Record| Summary.Push(Record));

	Flush(&mut State).into_iter().for_each(|Record| Summary.Push(Record));

	Summary
}
