//! Record one marker of a fixed size, so catalog lengths are predictable.

use crate::Session::{Catalog::Marker::Entry::Struct as MarkerEntry, State::Struct as AphroditeState};

pub(crate) fn Fn(s:&mut AphroditeState, hash:&str, Turn:usize) {
	s.Marker.Record(MarkerEntry {
		hash:hash.into(),
		CCRType:"text".into(),
		Size:100,
		Preview:"[text] some preview content here".into(),
		Turn,
		Center:None,
		meta:None,
	});
}
