//! Which task a poll belongs to.
//!
//! Which task a decoded poll belongs to.
//!
//! Two identities are consulted before position, because a poll envelope names
//! both: the command line it polled and the process it polled. The command is
//! checked first - it is the task's own identity (`Task::Struct::ID` is its
//! hash), so a match is exact - and the execution identity is recorded on the
//! task the first time a poll names it, which is what makes a second poll of the
//! same process land on the same task.
//!
//! The two are compared as the types they are: a command LINE against a command line,
//! an `Execution` against an `Execution`. They used to be two `String`s, which is
//! how a comparison can silently cross the two identities.
//!
//! A poll that names a command no tracked task is running is *not* attributed to
//! an unrelated task: it is a poll for a process this session does not track, so
//! the answer is `None` and the result passes through as ordinary output. Only a
//! wire shape that names nothing at all - a bare text result - falls back to the
//! oldest running task, which is the only attribution such a result supports.

use crate::Runtime::Poll::{
	Event::Struct as Wire,
	Registry::Reader::Struct as Reader,
	Task::{Status::Enum as Status, Struct as Record},
};

/// The one task this poll applies to.
pub(crate) fn Fn(This:&Reader, Event:&Wire<'_>) -> Option<usize> {
	let Running = |Task:&Record| Task.Status == Status::Running;

	let ByCommand = Event
		.Command
		.as_deref()
		.and_then(|Named| This.Tasks.iter().position(|Task| Running(Task) && Task.command == Named));
	let ByExecution = Event.Execution.as_ref().and_then(|Named| {
		This.Tasks
			.iter()
			.position(|Task| Running(Task) && Task.Execution.as_ref() == Some(Named))
	});
	let Oldest = This.Tasks.iter().position(Running);

	match Event.Command.as_deref() {
		// A named command that matches nothing is a poll for an untracked process.
		Some(_) => ByCommand.or(ByExecution),
		None => ByExecution.or(Oldest),
	}
}
