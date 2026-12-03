//! Initial `FillPct` (×100), computed from `InitialRatio` exactly the way `AppState::Compute` does.

use super::InitialRatio::Const as InitialRatio;

/// Initial `FillPct` (×100), computed from `InitialRatio` exactly the way
/// `AppState::Compute` does (90.00% at the 2.0× initial EMA) - a const fn so
/// the manual 9000/200 sync can never drift (W2-8). `0` is unreachable: the
/// initial EMA is never zero, so the fill is always inside `[1, 99]`.
pub(crate) const fn Fn() -> u64 {
	// `Ord::clamp`/`max`/`min` are not const on this toolchain, so the [1, 99]
	// bound is expressed with `saturating_sub`: the first line is `min(raw, 99)`,
	// the second raises a zero to 1. Both are `const fn`, so the value is a
	// bound and not a branch.
	let raw = 100u64.saturating_sub(InitialRatio / 20);
	let Capped = raw - raw.saturating_sub(99);

	(Capped + 1u64.saturating_sub(Capped)) * 100
}
