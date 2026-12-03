//! The recall-catalog summary.
//!
//! One leaf per section of the line, in emission order, and `Fn` joins them:
//! `MarkerDelta`, `Archived`, `FileDelta`, `Workers`, `Intent`. A section
//! that has nothing to report answers `None`, so the join never leaves a stray
//! separator and the model never reads a section that says nothing.
//!
//! `Marker` is the stored side of the same catalog - the bounded ring of
//! recorded markers and its entry type - which the sections above read. The
//! remaining families are generation: they render the catalog, they do not
//! own its data.

//! Catalog generation - port of plugins/aphrodite/_hooks/catalog.py
//!
//! Builds the compression catalog with by-type grouping, total savings, conversation
//! turns and referenced files. Supports toc (compact) and full modes.
//!
//! Two surfaces, one state: `Build.rs` emits the JSON the `AphroditeCatalog` tool and the
//! C ABI return, `Format.rs` emits the markdown table an agent reads inline, and `Size.rs`
//! is the byte rendering both of them print. `Mode.rs` is the projection the caller asked
//! for, parsed once at the boundary. The table's columns and the JSON's keys are
//! consumed outside this crate, so they are a wire contract, not presentation.
//!
//! The generation families are declared here and define nothing; `Marker` is
//! the stored catalog they read. A consumer names the leaf
//! (`Session::Catalog::Build::Fn`), so the file that defines an item is the only place it is
//! defined and there is exactly one way to spell it.

pub mod Archived;
pub mod Build;
pub mod FileDelta;
pub mod Format;
pub mod Intent;
pub mod Marker;
pub mod MarkerDelta;
pub mod Mode;
pub mod Size;
pub mod Workers;

use crate::Session::{
	Catalog::{
		Archived::Fn as Archived,
		FileDelta::Fn as FileDelta,
		Intent::Fn as Intent,
		MarkerDelta::Fn as MarkerDelta,
		Workers::Fn as Workers,
	},
	State::Struct as AphroditeState,
};

/// Per-turn catalog summary - delta-only emission for markers AND files
/// (04-F1/F4).
///
/// Markers: +N new compressions this turn, or a "no change" cache-stable line.
/// Files: +N new files this turn, or a "no change" cache-stable line.
/// Archived turns: count only (changes slowly, ~40 chars, acceptable).
///
/// Once-per-turn contract: `Context::Flow::Turn::Fn` is the only
/// production caller and invokes this exactly once per turn. The
/// `last_emitted_*` watermarks are committed only after the summary string is
/// fully assembled, so a failure while building it can never desync the delta
/// bookkeeping from what was actually emitted.
///
/// The five sections are five optional lines in a fixed order, joined by one
/// space. A section that has nothing to say answers `None` rather than an empty
/// string, so "absent" and "empty" are the same fact and the join cannot leave a
/// stray separator.
pub fn Fn(State:&mut AphroditeState) -> String {
	let CurrentMarkers = State.Marker.Recent.len();
	let PreviousMarkers = State.Marker.Emitted;
	let CurrentFiles = State.File.Recent.len();
	let PreviousFiles = State.File.Emitted;
	let NewMarkers = CurrentMarkers.saturating_sub(PreviousMarkers);
	let NewFiles = CurrentFiles.saturating_sub(PreviousFiles);

	let Sections = [
		MarkerDelta(&State.Marker.Recent, NewMarkers, CurrentMarkers),
		Archived(State.Turn.Index.len()),
		FileDelta(&State.File.Recent, NewFiles, CurrentFiles),
		Workers(State.PollWorker.Enable, &State.PollWorker.Tasks),
		Intent(State.Configuration.CatalogIntentHints, &State.Marker.Recent, CurrentMarkers),
	];
	let Summary = Sections.into_iter().flatten().collect::<Vec<String>>().join(" ");

	// Commit both watermarks only now, after the string is fully assembled: the
	// two counters advance together, and a mid-build failure cannot leave one
	// side of the delta bookkeeping ahead of the other.
	State.Marker.Emitted = CurrentMarkers;
	State.File.Emitted = CurrentFiles;

	Summary
}
