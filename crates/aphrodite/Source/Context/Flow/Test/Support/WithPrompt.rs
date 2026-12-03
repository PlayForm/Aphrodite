//! A state with a templates table holding exactly one prompt entry.

use crate::Session::State::Struct as AphroditeState;

pub(crate) fn Fn(name:&str, Tmpl:&str) -> AphroditeState {
	let mut s = AphroditeState::default();
	s.Configuration.Templates = Some(crate::Session::Template::Struct::default());
	s.Configuration
		.Templates
		.as_mut()
		.unwrap()
		.Prompts
		.insert(name.into(), Tmpl.into());
	s
}
