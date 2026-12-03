//! The marker registration: one value, one publication.
//!
//! What a marker render needs from the configuration is a grammar and a hint,
//! and it needs both at once. Keeping them as three process-globals (a format
//! `Option<String>`, a hint `String` and an `AtomicBool` knob) allowed a render
//! to observe a format from one registration and a hint from the next; keeping
//! them as one value under one lock makes that mixture unrepresentable.
//!
//! - `Struct` (this file) - the published value: `Grammar` plus `Hint`.
//! - `Published/` - the one static.
//! - `Set.rs` - the writer, and the only place the configuration's three-key
//!   surface is interpreted.
//! - `With.rs` - the reader, a closure so nothing is cloned per render.
//! - `Guard.rs` - the test serialisation, compiled only under `cfg(test)`.

//! The registration as one value.

#[cfg(test)]
pub mod Guard;
pub mod Published;
pub mod Set;
pub mod With;

use super::Grammar::Enum as Grammar;

/// Everything a marker render needs from the configuration, published as one
/// value.
///
/// The two fields are read together on every marker, so they are stored
/// together: as three separate process-globals a render could observe a format
/// from one registration and a hint from the next, and a hot reload lands
/// exactly between them. One lock and one value make that mixture
/// unrepresentable.
///
/// `Hint` is `Option<String>` rather than the `String` + `AtomicBool` pair this
/// replaces, because the renderer cannot distinguish "the `[prompts]
/// ccr_marker_hint` knob is off" from "the knob is on and no hint string is
/// registered" - both emit nothing. The knob decides at registration time, which
/// is the only place the difference exists.
pub(crate) struct Struct {
	pub(crate) Grammar:Grammar,
	pub(crate) Hint:Option<String>,
}
