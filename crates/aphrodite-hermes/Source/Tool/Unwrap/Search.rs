//! The search-envelope shapes: match rows, not a match count.
//!
//! Real Hermes `search_files` results ship either a `matches` array or a
//! path-grouped `matches_text` block, and the preview counts `path:line:content`
//! rows. Both forms are normalised to those rows, which is why a 5,000-hit
//! search previews with the real count instead of `[search:20 hits ...]`.
//!
//! Layout: `Payload/` decides WHICH form arrived and holds the two variants,
//! `Rows/` normalises each form, `Total/` renders the count-only fallback, and
//! this facade composes them. The three outcomes are distinct by construction: a
//! search with rows, a search without per-match content, and a payload that is
//! not a search at all (`None`).
//!
//! Compose a search envelope's payload into the value the classifier reads.

pub mod Payload;
pub mod Rows;
pub mod Total;

use serde_json::{Map, Value};

/// Rebuild a search envelope's matches as grep-style `path:line:content` rows.
///
/// Returns `Some((body, ccr_type))` where `ccr_type` is `"search"` for real rows
/// and `"text"` for the count-only fallback (`"N total"`), or `None` when the
/// object is not a search envelope at all.
///
/// This leaf renders; it decides nothing. Which form arrived, and whether the
/// object is a search at all, is `Payload::Resolve::Fn`'s decision, and the
/// match below is total over that value - so a new payload form cannot reach the
/// classifier without a rendering arm here.
///
/// The cheap `total_count` guard lives in the resolver, ahead of any row work:
/// an envelope that would have been rejected never pays for normalisation.
pub(crate) fn Fn(Object:&Map<String, Value>) -> Option<(String, &'static str)> {
	match Payload::Resolve::Fn(Object)? {
		Payload::Enum::Rows(Rows) => Some((Rows.join("\n"), "search")),
		Payload::Enum::Total { Count, Truncated } => Some((Total::Fn(Count, Truncated), "text")),
	}
}
