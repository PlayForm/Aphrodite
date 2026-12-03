//! Waiting for a child process, bounded by a deadline.

pub mod Poll;

use std::process::ExitStatus;

/// The three ways waiting on the registration command can end.
///
/// Expiry is its own variant rather than an `Option<ExitStatus>`: the caller has
/// to *kill* the child when the deadline passes and has to *report* it
/// differently from a process that refused, and collapsing both into `None`
/// would force the caller to recover the difference from nothing.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Enum {
	/// The command exited; the status carries its code, or its signal.
	Exited(ExitStatus),
	/// The deadline passed with the command still running.
	Expired,
	/// Waiting itself failed - the child could not be reaped.
	Failed,
}
