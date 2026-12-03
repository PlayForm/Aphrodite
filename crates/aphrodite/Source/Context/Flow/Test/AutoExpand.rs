//! Auto-expand guidance: injected only while `state.auto_expand` is on, and
//! rendered through the prompt renderer so a configured template wins.

use super::Support::WithPrompt;
use crate::{Context::Flow::Turn::Fn as Assemble, Session::State::Struct as AphroditeState};

#[test]
fn Injected() {
	let mut s = AphroditeState::default();
	s.Configuration.AutoExpand = true;
	s.Turn.Counter = 5;
	s.Configuration.FlowBudgetChars = 4000;
	let Context = Assemble(&mut s, None);
	assert!(
		Context.contains("[auto-expand:") && Context.contains("Tool outputs are auto-expanded"),
		"auto-expand guidance must be injected when enabled: {Context}"
	);
}

#[test]
fn Absent() {
	let mut s = AphroditeState::default(); // auto_expand = false
	s.Turn.Counter = 5;
	s.Configuration.FlowBudgetChars = 4000;
	let Context = Assemble(&mut s, None);
	assert!(
		!Context.contains("[auto-expand:") && !Context.contains("auto-expanded"),
		"absent auto-expand must inject no guidance: {Context}"
	);
}

#[test]
fn Template() {
	let mut s = WithPrompt("auto_expand_guidance", "inline {limit} limit");
	s.Configuration.AutoExpand = true;
	s.Turn.Counter = 5;
	s.Configuration.FlowBudgetChars = 4000;
	let Context = Assemble(&mut s, None);
	assert!(
		Context.contains("[auto-expand: inline {limit} limit]"),
		"configured template must win over the fallback: {Context}"
	);
}
