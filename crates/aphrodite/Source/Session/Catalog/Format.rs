//! The markdown catalog table.
//!
//! `Fn` (this file) is the two-case decision (empty catalog versus a table) and `Table.rs` is the
//! renderer for the non-empty one. The split is what keeps the "No compressed items
//! yet." body from living inside a builder that has already emitted a header.

//! Render the human-readable catalog table.

pub mod Table;

use self::Table;
use crate::Session::State::Struct as AphroditeState;

/// Format the catalog as a markdown table (for LLM consumption).
///
/// The empty catalog is a different BODY, not a table with no rows: it says so and
/// returns, which is why emptiness is a binding rather than a test beside the
/// renderer. `Table::Fn` then owns the whole non-empty shape - header, rows and the
/// "N more entries" footer - so the two cases cannot drift into one another.
pub fn Fn(State:&AphroditeState) -> String {
	let Items = &State.Marker.Recent;

	let Some(Items) = (!Items.is_empty()).then_some(Items) else {
		return "No compressed items yet.".to_string();
	};

	Table::Fn(State, Items)
}
