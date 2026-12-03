//! The lifecycle vocabulary as its own module, so `Record` can name a status
//! without the task record and the status enum living in one file.
//!
//! Lifecycle state of one backgrounded task.
//!
//! `Running` is the only state in which the agent is expected to poll. A finished task
//! owns the identity of its stored output AND its outcome: `Done` carries no exit code
//! because success IS exit zero, and `Failed` carries a `NonZeroI32` because a failure
//! with code zero is not a thing. That is what makes "finished but no output recorded"
//! and "failed with exit 0" unrepresentable - the old shape kept a status beside two
//! `Option` fields and an `i32`, and the renderer had to invent a `?` for the case the
//! type allowed but nothing could produce.
//!
//! `Stale` is not a failure - it means the agent walked away, and the expiry pass
//! drops the task without ever claiming it failed.

pub mod Exit;
pub mod Rank;
pub mod Stored;

use std::num::NonZeroI32;

use crate::Runtime::Poll::Task::Status::Stored::Struct as Payload;

/// Status of a backgrounded task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// Task is still running - agent should keep polling.
	Running,
	/// Task completed successfully, with where its output was stored.
	Done {
		/// Where its output was stored.
		Output:Payload,
	},
	/// Task failed, with the code that failed it and where its output was stored.
	Failed {
		/// The non-zero exit code that failed it.
		ExitCode:NonZeroI32,
		/// Where its output was stored.
		Output:Payload,
	},
	/// Agent hasn't polled in `Age` turns - abandoned.
	Stale,
}
