//! Resolve the tool-result delivery policy from the session.

use crate::{
	Hook::{AutoExpand::Applies::Fn as Applies, ToolResult::Policy::Struct},
	Session::State::Struct as AphroditeState,
};

/// Snapshot every knob a tool-result transform decides from.
///
/// One read of the session per transform, before any gate runs, so the gates
/// themselves are pure. The auto-expand predicate is evaluated exactly once
/// here; it used to be evaluated at threshold gating, at live-container
/// selection and again at expansion, and three evaluations of one predicate are
/// three chances for them to disagree.
pub(crate) fn Fn(State:&AphroditeState, Content:&str) -> Struct {
	Struct {
		AutoExpand:Applies(State, Content),
		Threshold:State.Configuration.ToolThreshold,
		Live:State.Configuration.LiveContainer,
		ChainSplit:State.ChainSplit.Enable,
	}
}
