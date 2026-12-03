//! Choose the marker shape for a piece of content: full or centred preview.
//!
//! "Smart" is only about which slice of the content is worth showing - the
//! marker grammar itself is fixed. The centre excerpt exists because the useful
//! part of a long output is rarely its first line.
//!
//! The preview and the metadata are rendered from ONE analysis value, so the
//! marker cannot show a preview arm for one content family and a metadata block
//! for another.

use crate::Transport::Analysis::Struct as ContentAnalysis;
use crate::Transport::Format::Fn as Format;
use crate::Transport::Metadata::Fn as GenerateMetadata;

/// Render the marker the model reads.
pub(crate) fn Fn(hash:&str, Analysis:&ContentAnalysis<'_>, Center:Option<&str>) -> String {
	let Metadata = GenerateMetadata(Analysis);
	// 1.5.0 (REFACTOR-PLAN §7): ALL types route through the single core builder
	// (`crate::Content::Preview::Entry`), the same one the Hermes hook/FFI path
	// uses, so proxy and hook previews can never drift.
	let Preview = crate::Content::Preview::Entry::Fn(Analysis.Ct(), Analysis.Content());

	Format(&Preview, Analysis.Ct(), &Metadata, Center, hash, Analysis.Size())
}
