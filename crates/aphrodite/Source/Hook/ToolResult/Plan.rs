//! The plan a tool-result transform selected.

use crate::{
	Content::Prepared::Struct as Prepared,
	Hook::{Reason::Enum as Reason, ToolResult::Input::Struct as Input},
};

/// What the tool-result path will do, decided before anything is executed.
///
/// Four plans, and the variants are the whole decision: nothing downstream
/// re-tests a threshold, a flag or the tool's name, so the policy cannot be read
/// two ways. `Split` exists because a backgrounded shell command's output
/// arrives as a `process` poll result, not as terminal output: without this arm
/// the chain markers would reach the model raw.
///
/// Each variant carries the operands it executes: `Live` and `Compress` own the
/// `Input` they transform, so a plan selected for one tool result cannot be
/// executed against another, and `Compress` carries the resolved `AutoExpand`
/// decision rather than leaving the executor to read it out of a policy.
/// `Split` owns its prepared batch, because whether content is a chain is a
/// property of the content - a split that yields fewer than two parts is not a
/// split, and the plan carries only batches that already passed that check.
pub enum Enum<'a> {
	/// Return the content untouched, for the stated reason.
	Passthrough(Reason),
	/// Store each chain segment as its own marker.
	Split(Prepared),
	/// Store this content as a live container and emit an instant marker.
	Live { Input:Input<'a> },
	/// Store this content and emit one ordinary marker.
	Compress { Input:Input<'a>, AutoExpand:bool },
}
