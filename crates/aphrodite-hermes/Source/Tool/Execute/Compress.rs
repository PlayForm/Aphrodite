//! Store-and-marker: the shared step behind `aphrodite_compress`, the smoke test
//! and every hook that turns content into a resolvable CCR entry.
//!
//! The one rule this module exists to enforce: the ORIGINAL content is hashed and
//! stored, and the unwrapped fragment is used only to choose a type and preview.
//! Retrieval must return exactly what was passed in - wrapper metadata like
//! `exit_code` included - or the tool is lossy in the one way that matters.
//!
//! `Classified` holds that choice as a value: `Classified::Resolve` decides which
//! body and which type the preview uses, and `Fn` hashes and stores the original.
//!
//! The store-and-marker step itself.

pub mod Classified;

use aphrodite::Session::Entry::Marker::Entry::Struct as MarkerEntry;
use aphrodite::Session::State::Struct as AphroditeState;

/// Store content in the session's inline store and record a catalog marker.
/// `Center` is an optional caller-supplied string that travels with the
/// marker (schema param `_ccr_center`) - previously documented but silently
/// dropped (F11); now threaded through to both the recorded catalog entry
/// and the rendered marker.
/// Returns `{hash, type, size, preview, marker}`.
///
/// It does not check for duplicates: compressing the same bytes twice records two
/// catalogue rows over one inline-store key, which is what makes the catalogue a
/// history of what the session did rather than a set of distinct blobs.
///
/// What the preview renders and what the type is filed under are
/// `Classified::Resolve`'s decision; this leaf hashes and stores the ORIGINAL
/// `Content`, never `Classified.Body`, so retrieval returns exactly what was
/// passed in.
pub(crate) fn Fn(State:&mut AphroditeState, Content:&str, Hint:&str, Center:Option<&str>) -> serde_json::Value {
	let Resolved = Classified::Resolve::Fn(Content, Hint);

	let Hash = aphrodite::Hook::Hash::Fn(Content);
	let Preview = aphrodite::Content::Preview::Entry::Fn(&Resolved.Kind, &Resolved.Body);
	let Marker =
		aphrodite::Session::Marker::Format::Fn(&Hash, &Resolved.Kind, Content.len(), &Preview, None, None, Center);

	State.Store.Put(Hash.clone(), Content.to_string());
	State.Marker.Record(MarkerEntry {
		hash:Hash.clone(),
		CCRType:Resolved.Kind.clone(),
		Size:Content.len(),
		Preview:Preview.clone(),
		Turn:State.Turn.Counter,
		Center:Center.map(|Center| Center.to_string()),
		meta:None,
	});

	serde_json::json!({
		"hash": Hash,
		"type": Resolved.Kind,
		"size": Content.len(),
		"preview": Preview,
		"marker": Marker,
	})
}
