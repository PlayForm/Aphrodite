//! Fixtures shared by the Flow test areas.
//!
//! `AphroditeState` is a plain struct with public fields, so a fixture builds
//! the smallest state that exercises the assembler rather than a full session.
//! Everything a test needs to observe is therefore set explicitly at the call
//! site, and no fixture hides a default that a later change could move.

pub mod AddMarker;
pub mod WithPrompt;

pub(super) use self::{AddMarker::Fn as AddMarker, WithPrompt::Fn as WithPrompt};

use crate::{
	Context::Directive::Model::Struct as Directive,
	Session::State::Struct as AphroditeState,
};

/// A state carrying one directive, active and ready to render.
pub(super) fn WithDirective(name:&str, body:&str) -> AphroditeState {
	let mut s = AphroditeState::default();
	s.Directive
		.Loaded
		.insert(name.into(), Directive { name:name.into(), Content:body.into() });
	s.Directive.Active = vec![name.into()];
	s
}
