//! The task set, and the operations that are allowed to change it.
//!
//! The registry is a borrowing view over the session's `PollWorker::Tasks` deque: the
//! field's type is fixed outside this package, so the registry owns the *rules*
//! rather than the storage. Capacity, deduplication, eviction order and the
//! poll/complete/expire transitions all live here; nothing outside pushes,
//! removes or retains directly, because those are the decisions that used to be
//! spread across four modules.
//!
//! `Reader` is the read half: a selection function can look at every task and
//! change none of them.
//!
//! The mutable view over the session's task deque.

pub mod Admit;
pub mod Admission;
pub mod Capacity;
pub mod Complete;
pub mod From;
pub mod Iterate;
pub mod IterateRev;
pub mod Poll;
pub mod Read;
pub mod ReadFrom;
pub mod Reader;
pub mod Retain;
pub mod Room;

use std::collections::VecDeque;

use crate::Runtime::Poll::Task::Struct as Record;

/// The task set, with its capacity.
///
/// Every mutation goes through an operation in this module's directory
/// (`Admit`, `Poll`, `Complete`, `Retain`), so "at most `Bound` tasks", "never
/// two running tasks with one identity" and "the victim is the oldest expendable
/// task" are enforced in one place instead of being re-derived by each caller.
pub(crate) struct Struct<'a> {
	/// The storage. Visible inside `Registry` only: outside, the operations are
	/// the surface.
	pub(super) Tasks:&'a mut VecDeque<Record>,
	/// The bound this registry keeps, non-zero by construction.
	pub(super) Bound:Capacity::Struct,
}
