//! The nested-marker walk, and its size-bounded variant.
//!
//! Resolution is recursive because a stored entry may itself contain markers, and those
//! entries may contain more. Two things make that safe: the traversal's PATH, which stops a
//! cycle instead of overflowing the stack, and the configured depth limit, which stops a
//! chain from expanding forever. Both belong to the traversal that owns them, so one
//! retrieval's guard cannot leak into the next - and the path is left as well as entered, so
//! "already on the path" means a cycle rather than "seen anywhere in this tree".
//!
//! - `Prior/` - what the walk already knows about a hash: cycle, depth cap, cache.
//! - `Walk/` - the fresh case: enter the path, resolve, scan, substitute, leave it.
//! - `Recursive.rs` - the dispatch that turns `Prior/` into one of the three answers or hands
//!   the hash to `Walk/`.
//! - `Inline` - the auto-expand question: is the resolved content small enough to inline in
//!   place of the marker?
//!
//! The last split exists because the two entry points have different contracts: the walk
//! always returns what it could resolve, while the auto-expand variant must return nothing at
//! all when the result is too large, so the caller keeps the marker. That is also why the
//! budget is a property of the traversal rather than a check at the end: the bounded entry
//! point hands the cap down and every level of the walk honours it while it builds.
//!
//! `clippy::module_inception` is allowed here on purpose: the walk IS the recursive resolver,
//! and `Recursive.rs` names the domain the same way `Configuration/Proxy/Proxy/`
//! does. The alternative is a synonym that says the same thing less precisely.
//!
//! The recursive resolution walk.
//!
//! One hash, its nested markers, their nested markers - until the content runs out of
//! markers or the depth limit is reached. Three invariants hold the walk together, and each
//! has a recorded failure behind it: a cycle must terminate rather than recurse, a hash
//! already resolved must reuse the cached value instead of being skipped, and an unresolved
//! nested hash must leave its original marker text in place. It is not a rewriter - see the
//! note in `Walk/` about the write-back that was removed and must not return.
//!
//! This leaf is the dispatch and nothing else: `Prior/` answers what is already known about
//! the hash, and `Walk/` does the work when nothing is. The three guards used to be three
//! `match <bool>` blocks at the top of this function, so the fact that they formed an ordered
//! prelude with three distinct answers was something a reader had to reconstruct from the
//! statement sequence.
//!
//! The answer is `Result<Expansion, Halt>` rather than `Option<String>`: what came back
//! (loaded or fully expanded) and why nothing came back (absent, or abandoned for budget) are
//! two different questions, and a nested reference has to answer both.

#![allow(clippy::module_inception)]

pub mod Inline;
pub mod Prior;
pub mod Walk;

use crate::Session::Resolve::{Expansion, Halt, Traversal::Struct as Traversal};
use self::{Prior, Walk};

/// Recursively resolve a hash and all nested CCR markers.
///
/// Cycle-safe via the traversal's path, and the cache it owns is shared across the whole
/// tree: once a hash is loaded, nested references to it reuse the cached value. Both belong
/// to the traversal, so a guard from one retrieval can never reach the next.
///
/// `Err(Halt::Absent)` means the top-level hash is not in the store; `Err(Halt::Budget)`
/// means a bounded traversal abandoned its output. It is not idempotent by accident: the same
/// call twice must give the same answer, which is exactly why nothing here writes back.
///
/// The depth limit is `AphroditeState::RecursiveDepth` - config-driven via
/// `APHRODITE_RECURSIVE_DEPTH`, default 5 in `AphroditeState::default()` and the config
/// loader, so the pre-port hardcoded constant's value is byte-identical when unset. Every
/// entry point takes a traversal, which reads the cap from the state it holds, so there is no
/// state-less path needing its own fallback.
pub(crate) fn Fn(Traversal:&mut Traversal, Hash:&str, Depth:usize) -> Result<Expansion::Enum, Halt::Enum> {
	match Prior::Classify::Fn(Traversal, Hash, Depth) {
		// On the path already: the entry as loaded is the only answer that terminates.
		Prior::Enum::Revisit => Traversal.Cached(Hash).cloned().ok_or(Halt::Enum::Absent),
		// At the cap the entry is answered as stored, never expanded further.
		Prior::Enum::AtCap => {
			Traversal
				.Load(Hash)
				.map(Expansion::Enum::Loaded)
				.ok_or(Halt::Enum::Absent)
		},
		// Resolved earlier in this tree, off the current path: reuse it.
		Prior::Enum::Cached(Cached) => Ok(Cached),
		Prior::Enum::Fresh => Walk::Fn(Traversal, Hash, Depth),
	}
}

