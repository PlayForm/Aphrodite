//! Serialize a state apply against the tests that read the process environment.

use crate::{Configuration::Document::Struct as Configuration, Session::State::Struct as AphroditeState};

/// Serialize a state apply against the tests that read the process environment.
///
/// `Apply::Startup::Fn` writes state only - the process globals are `Apply::Global::Fn`'s
/// business - so the guard here is about the environment and the cwd the directive
/// discovery reads, not about a global this function writes.
pub(crate) fn Fn(cfg:&Configuration, State:&mut AphroditeState) {
	let _G = crate::Session::Marker::Format::Registration::Guard::Fn();

	cfg.Startup(State);
}
