//! Classify a hash against what the walk already knows.
//!
//! Implementation detail: `Remaining` (private helper) used only by `Fn`.

use std::cmp::Ordering;

use crate::Session::Resolve::Traversal::Struct as Traversal;
use super::Enum;

/// Decide how the walk should treat `Hash`.
///
/// The order of the three questions is the contract and is preserved exactly: cycle, then
/// depth, then cache. It is not the obvious order - the cache is consulted only when the cap
/// has not been reached - and both halves have a recorded failure behind them (F9: a capped
/// hash answered "absent" when it fell back to the cache; F4: a nested hash already loaded was
/// skipped instead of substituted from the cache).
///
/// The cycle answer is a value, not a return: a hash already on the path carries the
/// answer with it, so the other two questions are the fallback that answer skips.
///
/// This function ASKS; it does not mark. Entering the path belongs to the walk that must also
/// leave it (`Recursive::Walk::Fn`), because a prelude that marked on the way past would mark
/// a hash whose expansion never started - which is exactly what the old never-popped set did
/// when a capped hash was recorded as visited for the rest of the tree.
pub(crate) fn Fn(Traversal:&Traversal, Hash:&str, Depth:usize) -> Enum {
	Traversal
		.Cycle(Hash)
		.then_some(Enum::Revisit)
		.unwrap_or_else(|| Remaining(Traversal, Hash, Depth))
}

/// The two questions after the cycle check: the depth cap, then the cache.
fn Remaining(Traversal:&Traversal, Hash:&str, Depth:usize) -> Enum {
	// The cap is compared as an ordering rather than as a boolean so the "there is depth
	// left" case is the only one that continues.
	let Ordering::Less = Depth.cmp(&Traversal.Cap()) else {
		return Enum::AtCap;
	};

	Traversal
		.Cached(Hash)
		.map_or(Enum::Fresh, |Cached| Enum::Cached(Cached.clone()))
}
