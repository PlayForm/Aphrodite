//! The applied poll: one of two outcomes, each owning what it produced.
//!
//! It used to be one struct with a `Transition` field beside an `Accumulated`
//! buffer that was only meaningful for a completion - a "transition plus possibly
//! meaningful fields" pair, which let completion preparation accept a progress
//! result and store an empty buffer under a fresh hash. The two variants now own
//! their own data, so that call cannot be written.
//!
//! There is no third variant for "this poll named no task of mine": that outcome is
//! `Apply::Fn`'s `None`, and it is a different fact - the poll was not consumed at
//! all, rather than consumed with no effect.
//!
//! The two outcomes a poll can have on a tracked task.

pub mod Finished;
pub mod Subject;

/// What applying a poll produced.
///
/// Two variants, not three: `Progressed` carries only the task it moved, and
/// `Completed` carries the moved-out output and the exit code that finished it. The
/// exit code is not an `Option` here and the output is not an empty string on the
/// progress path - each variant holds exactly what its case has.
#[derive(Debug, Clone)]
pub(crate) enum Enum {
	/// The poll carried output but no exit code: the task is still running, and its
	/// accumulator grew by whatever fitted.
	Progressed(Subject::Struct),
	/// The poll carried the exit code: the task is finished with it, and the
	/// accumulator's buffer has been moved out into this value.
	Completed(Finished::Struct),
}
