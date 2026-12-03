//! Pre-execution predicate: only the command is known (the tool has not run yet).

use crate::{
	Runtime::Poll::Should::{Command::Fn as Match, Entry::Project::Fn as Pair},
	Session::Identity::Command::Struct as Command,
};

/// Pre-execution predicate: only the command is known (the tool has not run yet).
///
/// Used by the `pre_tool_call` hook to decide whether to auto-inject
/// `background=true`; the shape is the same pair `After` answers, so the two hooks
/// cannot disagree about which command is backgroundable. `All` is the
/// `poll_worker_all` switch: true backgrounds every non-empty command, false only
/// the known-slow prefixes.
pub fn Fn(command:Option<&str>, All:bool) -> Option<(Command, String)> { Match(command, All).map(Pair) }
