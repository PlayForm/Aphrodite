//! Poll-result ingestion: decode, apply, then interpret.
//!
//! The two phases are load-bearing and now explicit. `Apply` mutates the registry
//! under its borrow; `Interpret` needs `&mut AphroditeState` to store the completed
//! output and record its marker. Doing it in one pass double-borrows the state,
//! which is what the old "phase 1 / phase 2" comments were working around.
//!
//! Poll-result ingestion: decode the wire, apply it to one task, interpret the
//! outcome.
//!
//! The observed time is read once, here, and injected into the event - nothing
//! below this line reads the clock, so the elapsed-time surface the live container
//! renders is a function of its inputs.
//!
//! Returns `true` when the poll was consumed (it applied to a tracked task), so the
//! caller skips normal compression; `false` lets the result pass through as
//! ordinary output.
//!
//! # The one chosen recovery policy
//!
//! Moving the accumulator out and recording the completion are two phases because the
//! second needs `&mut AphroditeState` and the first holds the registry's borrow. They
//! are kept inside THIS function - one synchronous call, one thread, no lock released
//! between them - which is the policy the two-phase split requires: a `VecDeque` index
//! is never carried across an interval in which the set could change, so the index the
//! completion is recorded against still names the task the poll applied to. The panic
//! case (a task left running with its accumulator handed off) is written off by the
//! expiry pass as stale, never as failed - see `Registry::Complete`.

pub mod Interpret;

use crate::{
	Runtime::Poll::{
		Apply::{Applied::Enum as Outcome, Fn as Apply},
		Decode::Fn as Decode,
		Registry::From::Fn as Registry,
		Update::Interpret::Fn as Interpret,
	},
	Session::State::Struct as AphroditeState,
};

/// Update a background task from a `process(action='poll')` result.
///
/// `true` when the poll was consumed - it applied to a tracked running task, whether it
/// progressed or completed it. `false` means the result names no task of ours and the
/// caller takes the normal compression path.
pub fn Fn(State:&mut AphroditeState, ToolName:&str, Content:&str) -> bool {
	let ObservedAtUnix = crate::Runtime::Prefetch::Clock::Fn();
	let Turn = State.Turn.Counter;

	let Outcome:Option<Outcome> = Decode(ToolName, Content, ObservedAtUnix).and_then(|Event| {
		let mut Tasks = Registry(&mut State.PollWorker.Tasks);

		Apply(&mut Tasks, &Event, Turn)
	});

	match Outcome {
		None => false,
		Some(Outcome) => {
			Interpret(State, Outcome);

			true
		},
	}
}
