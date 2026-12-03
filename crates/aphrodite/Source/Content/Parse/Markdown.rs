//! Markdown heading parsing - aggregate headings into the document summary.

use crate::Content::{Input::Struct as Input, Parse::Record::Markdown::Fn as Heading};
use crate::Content::Summary::Markdown::Struct as Summary;

/// Parse a document into its per-level heading counts and its first heading.
///
/// One fold, so the counts and the first heading are filled in the same pass. It is not
/// a table of contents: only headings are read, so a document that is all prose yields
/// an empty summary rather than an error.
pub(crate) fn Fn(Inp:&Input<'_>) -> Summary {
	Inp.raw
		.lines()
		.filter_map(Heading)
		.fold(Summary::new(), |mut Summary, Heading| {
			Summary.Push(Heading);

			Summary
		})
}
