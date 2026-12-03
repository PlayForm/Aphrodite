//! Ephemeral directive activations - the one-shot and TTL nudges.
//!
//! A named directive lives in `state.directives` and is activated by name; an
//! ephemeral entry is different in kind: it carries literal text synthesized
//! by a feature at the moment it is needed (error-loop breaker, redundant-read
//! deflector, auto-swap announce) and expires on its own. Keeping the type
//! here rather than in `crate::Context::Directive` is what stops the ephemeral path from
//! growing a name-resolution path it does not have.
//!
//! - `Struct` - the loaded set, the active names, the nudges, the latch and
//!   their seed.
//! - `Entry.rs` - one ephemeral activation (the item).
//!
//! The conversational-directive domain's own fields.
//!
//! Split out of `State::Struct` so the directive verbs and the turn-context
//! assembler take `&mut Directive::Struct`: loading, activating, swapping and
//! resetting directives needs the loaded set, the active names, the ephemeral
//! nudges and the manual-mutation latch - not the store, the markers or the
//! configuration.

pub mod Entry;

use std::collections::HashMap;

/// The directive set: everything loaded, the subset active, the ephemeral
/// nudges, and the turn a manual mutation last happened on.
///
/// `Default` is the seed: nothing loaded, nothing active, no latch.
#[derive(Clone, Default)]
pub struct Struct {
	/// All loaded directives (name → content).
	pub Loaded:HashMap<String, crate::Context::Directive::Model::Struct>,
	/// Currently active directive names (the ones injected into context).
	pub Active:Vec<String>,
	/// Ephemeral (one-shot / TTL) directives - inline nudges that render once
	/// (or for a bounded number of turns) then self-purge (P3/T9). Distinct
	/// from `Directive::Active` (permanent-until-removed named entries).
	pub Ephemeral:Vec<Entry::Struct>,
	/// Turn number of the most recent MANUAL `AphroditeDirective` mutation
	/// (swap/add/remove/reset). Latches phase-aware auto-swaps out (P6); set by
	/// `Directive::Action::Fn` on any successful mutation.
	pub Manual:Option<usize>,
}
