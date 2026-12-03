//! The command-prefix table and the matcher that consults it.
//!
//! This is the only place that knows which commands are presumed slow. It is a
//! denylist of known-slow prefixes, not a timer: by default an unknown command is
//! never backgrounded however large its output, because backgrounding something that
//! has already finished would hand the agent a marker to poll for work that is done.
//! `poll_worker_all` overrides that default deliberately: every non-empty command is
//! backgrounded, and the table is bypassed.
//!
//! Match a command against the known-slow table and mint its identity.
//!
//! `None` for an empty or absent command - a command the poll worker cannot see is
//! a command it must not background, since the resulting task could never be
//! matched back to a poll. The empty case needs no test of its own: an empty string
//! cannot start with a non-empty prefix.

pub mod Prefix;

use crate::{
	Runtime::Poll::Should::{Command::Prefix::Const as Slow, Plan::Struct as Background},
	Session::Identity::Command::Struct as Command,
};

/// The identity and label for `command`, when it is backgroundable.
///
/// `All` selects the rule: false consults the known-slow table (the safe
/// mode - an unknown command is never backgrounded however large its
/// output, because backgrounding something that has already finished would
/// hand the agent a marker to poll for work that is done); true backgrounds
/// every non-empty command. The table stays the only owner of "which
/// commands are presumed slow", and this is the only place the mode is
/// applied, so the pre-hook and the post-hook cannot disagree.
pub(crate) fn Fn(command:Option<&str>, All:bool) -> Option<Background> {
	let Command = command?.trim();
	if Command.is_empty() {
		return None;
	}
	let Lower = Command.to_lowercase();

	if !All && !Slow.iter().any(|Prefix| Lower.starts_with(*Prefix)) {
		return None;
	}

	Some(Background {
		Identity:Command::from(headroom_core::ccr::compute_key(Command.as_bytes())),
		Label:Command.chars().take(60).collect(),
	})
}
