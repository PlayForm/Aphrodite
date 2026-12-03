//! Poll-worker status is injected only while the worker is enabled.

use crate::{Context::Flow::Turn::Fn as Assemble, Session::State::Struct as AphroditeState};

#[test]
fn Disabled() {
	let mut s = AphroditeState::default();
	s.PollWorker.Enable = false;
	s.Turn.Counter = 5;
	crate::Runtime::Poll::Insert::Fn(&mut s, "t1".into(), "terminal".into(), "cargo build".into(), 1);
	let Context = Assemble(&mut s, None);
	assert!(
		!Context.contains("[poll workers]"),
		"disabled flag must omit poll worker status: {Context}"
	);
}

#[test]
fn Enabled() {
	let mut s = AphroditeState::default();
	s.PollWorker.Enable = true;
	s.Turn.Counter = 5;
	crate::Runtime::Poll::Insert::Fn(&mut s, "t1".into(), "terminal".into(), "cargo build".into(), 1);
	let Context = Assemble(&mut s, None);
	assert!(
		Context.contains("[poll workers]"),
		"enabled flag must include poll worker status: {Context}"
	);
}
