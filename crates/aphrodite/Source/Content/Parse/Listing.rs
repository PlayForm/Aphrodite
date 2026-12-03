//! Directory-listing line parsing - aggregate entries into the listing summary.
//!
//! Two relations: `Keep` decides which listing lines are entries at all, and `Kind`
//! decides what one listing entry is.

pub mod Keep;
pub mod Kind;

use crate::Content::{
	Input::Struct as Input,
	Parse::Record::Listing::Fn as Entry,
	Summary::Listing::Struct as Summary,
};

/// Parse a directory listing into its file and directory counts and its extensions.
///
/// One fold over the entries the keep rule admits, so the counts and the extension
/// tally are filled in the same pass. It is not a tree: nesting is flattened, so a
/// listing of directories and a deep tree report the same two counts.
pub(crate) fn Fn(Inp:&Input<'_>) -> Summary {
	Inp.raw
		.lines()
		.filter(|Line| Keep::Fn(Line))
		.map(Entry)
		.fold(Summary::new(), |mut Summary, Entry| {
			Summary.Push(Entry);

			Summary
		})
}
