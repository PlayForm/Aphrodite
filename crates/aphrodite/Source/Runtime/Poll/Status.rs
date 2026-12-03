//! The turn-context status renderer for active tasks.
//!
//! Off-path output is byte-identical to the pre-port renderer - the live-container
//! line appears only when `state.live_container` is on, so enabling the feature can
//! never silently reshape the lines an agent has already been conditioned on. Only
//! running tasks are listed: a finished task is the nudge's job, not the status
//! block's.
//!
//! Render the poll-worker block the agent reads at the top of a turn.
//!
//! The header is emitted from the active list itself, so an empty set produces an
//! empty string by construction rather than by a branch: no active task means no
//! section, which is what keeps a quiet turn byte-identical to a turn before the
//! feature existed.

pub mod Detail;

use crate::{
	Runtime::Poll::{
		Registry::{Iterate::Fn as Iterate, ReadFrom::Fn as ReadFrom},
		Status::Detail::Fn as Detail,
		Task::{Status::Enum as Status, Struct as Record},
	},
	Session::State::Struct as AphroditeState,
};

/// Render bg task status lines for injection into `BuildTurnContext`.
/// Returns empty string if no active tasks.
///
/// The empty string is the contract, not a fallback: a turn with no running task
/// renders no section at all, so a quiet turn stays byte-identical to a turn from
/// before the poll worker existed.
pub fn Fn(State:&AphroditeState) -> String {
	let Tasks = ReadFrom(&State.PollWorker.Tasks);
	// The feature flag is part of the renderer's contract, not a caller's: a disabled
	// poll worker renders no section at all, so "the feature is off" and "nothing is
	// running" produce the same empty string and cannot drift apart.
	let Active:Vec<&Record> = Iterate(&Tasks)
		.filter(|Task| State.PollWorker.Enable && Task.Status == Status::Running)
		.collect();

	Active
		.first()
		.map(|_| format!("[poll workers] {} active task(s):", Active.len()))
		.into_iter()
		.chain(
			Active
				.iter()
				.take(3)
				.flat_map(|Task| Detail(State.Configuration.LiveContainer, Task)),
		)
		.collect::<Vec<String>>()
		.join("\n")
}
