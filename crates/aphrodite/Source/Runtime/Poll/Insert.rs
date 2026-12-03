//! Admitting a new task.
//!
//! The decision to background a command lives in `Should`; the identity, the label
//! and the capacity rule live here and in the registry. This leaf only wires them:
//! build the record, hand it to the registry, and let the registry report what it
//! did with it.
//!
//! Admit a new background task.
//!
//! Deduplication and eviction are the registry's: a running task with the same
//! command identity is not tracked twice, and at capacity the victim is the oldest
//! expendable task (stale, then finished, then running). The eviction is returned
//! by the registry rather than logged here, because "which task made room" is a
//! fact about the set, not about this call.

use crate::{
	Runtime::Poll::{
		Registry::{Admit::Fn as Admit, From::Fn as Registry},
		Task::New::Fn as New,
	},
	Session::{Identity::Command::Struct as Command, State::Struct as AphroditeState},
};

/// Insert a new background task, evicting the oldest expendable one at capacity.
///
/// `TaskID` is a `Command`, not a string: the caller that mints it is
/// `Should::Command` (a hash of the command line) and the caller that compares it is
/// `Registry::Room` (deduplication). Keeping the type means those two cannot be handed
/// an execution identity or a content hash by mistake.
pub fn Fn(State:&mut AphroditeState, TaskID:Command, Tool:String, command:String, Turn:usize) {
	let ObservedAtUnix = crate::Runtime::Prefetch::Clock::Fn();
	let Task = New(TaskID, Tool, command, Turn, ObservedAtUnix);

	Admit(&mut Registry(&mut State.PollWorker.Tasks), Task);
}
