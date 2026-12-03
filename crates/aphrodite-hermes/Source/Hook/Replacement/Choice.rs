//! What Hermes substitutes for a compressed result.
//!
//! One variant per outcome, each carrying what it needs and nothing else. The
//! variants are the lifecycle: `Passthrough` is the absence of a replacement,
//! and it is NOT an empty string - Hermes honours any string return as the
//! replacement, so an empty string erases the output instead of leaving it
//! alone.

pub mod Chain;
pub mod Expanded;
pub mod Marker;
pub mod Resolve;

/// What Hermes should substitute for a tool/terminal result.
///
/// The borrow is deliberate: `Expanded` and `Marker` point into the payload the
/// hook just built, and the value is rendered in the same synchronous interval -
/// nothing queues it. `Chain` is owned because joining N markers produces text
/// that exists nowhere else.
pub(crate) enum Enum<'a> {
	/// Per-segment markers, one per line - the fine-grained chain-split form.
	Chain(String),
	/// The auto-expanded text, resolved inline so no marker reaches the model.
	Expanded(&'a str),
	/// One CCR marker, optionally preceded by the dev-only debug line.
	Marker(&'a str),
	/// No replacement: leave the original output untouched.
	Passthrough,
}
