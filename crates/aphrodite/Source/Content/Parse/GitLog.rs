//! `git log` record parsing - a record-boundary state machine.
//!
//! A log is a sequence of records that each open with a `commit <hash>` header. The
//! subject of a record is the first line after its headers that carries text - and the
//! search for it must stop at the next `commit` header, because a commit with an empty
//! message has no subject and inheriting the next commit's subject names the wrong
//! change in a preview whose whole content is its two endpoints.
//!
//! Five relations, in the order they run:
//!
//! - `Classify` - classify one git-log line into the event the record machine reads;
//! - `Event` - the classified line the git-log record machine consumes;
//! - `State` - where the git-log record machine is;
//! - `Transition` - advance the git-log record machine by one event;
//! - `Flush` - close the open git-log record.
//!
//! Drive the record machine over a log and aggregate the records.

pub mod Classify;
pub mod Event;
pub mod Flush;
pub mod State;
pub mod Transition;

use crate::Content::{Input::Struct as Input, Summary::GitLog::Struct as Summary};

/// Parse a `git log` dump into its commit count and its two endpoints.
///
/// The events are fed in input order and each completed record is folded into the
/// summary, which retains only the first and the last - so the memory this holds is two
/// records regardless of how long the log is. The flush at the end closes the last
/// record, which is the only boundary the per-event flush cannot see. It is not a
/// graph: nothing about ancestry is read.
pub(crate) fn Fn(Inp:&Input<'_>) -> Summary {
	let mut Machine = State::Enum::Outside;
	let mut Summary = Summary::new();

	Inp.raw
		.lines()
		.map(Classify::Fn)
		.filter_map(|Event| Transition::Fn(&mut Machine, &Event))
		.for_each(|Record| Summary.Push(Record));

	Flush::Fn(&mut Machine).into_iter().for_each(|Record| Summary.Push(Record));

	Summary
}
