//! The `PostLLMCall` expiry pass: write off tasks nobody is polling.
//!
//! Two separate clocks live here and they are not the same number. A running task
//! goes stale when the agent has not polled it for `Age` turns; a
//! finished task is dropped a lifetime after it started, so the agent has a
//! window to retrieve output the nudge already announced. Collapsing the two into
//! one threshold either kills a live build or forgets a completion the agent was
//! told about.
//!
//! The `PostLLMCall` expiry entry point.
//!
//! Called from `Hook::LLM::Post` after the turn counter advances, so the age
//! comparisons see the turn the agent is about to be told about. The report is
//! available to the caller that wants it; this entry point does not consume it,
//! because nothing on the turn path acts on an expiry beyond the removal itself.

pub mod Apply;
pub mod Decide;
pub mod Decision;
pub mod Lifetime;
pub mod Report;

use crate::{
	Runtime::Poll::{Expire::Apply::Fn as Apply, Registry::From::Fn as Registry},
	Session::State::Struct as AphroditeState,
};

/// Expire background tasks that the agent has stopped polling.
pub fn Fn(State:&mut AphroditeState) {
	let Turn = State.Turn.Counter;
	let mut Tasks = Registry(&mut State.PollWorker.Tasks);

	let _Report = Apply(&mut Tasks, Turn);
}
