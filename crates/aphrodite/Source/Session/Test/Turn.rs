//! The turn counter advances and the scan cursor resets.

use crate::{Session::Turn::Advance::Fn as Turn, Session::State::Struct as AphroditeState};

#[test]
fn Advance() {
	let mut s = AphroditeState::default();
	assert_eq!(Turn(&mut s.Turn), 1);
	assert_eq!(Turn(&mut s.Turn), 2);
	assert_eq!(s.Turn.Scanned, 0);
}
