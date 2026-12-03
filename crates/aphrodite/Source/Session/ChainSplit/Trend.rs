//! Which way the retrieval ratio moves the split threshold.
//!
//! `Enum` is the movement, `Decide` is the rule that chooses it. The rule is
//! a pure function of the ratio and the bounds, so it can be read - and changed
//! - without the state that produced the ratio.
//!
//! The threshold movement, as a value.

pub mod Decide;

/// Which way one adaptation step moves the minimum-segment threshold.
///
/// Three variants, not two booleans and not a signed delta: the dead band
/// between the two ratio thresholds is a real outcome (hold), and it is the
/// reason a single noisy window cannot oscillate the threshold every turn.
/// A `isize` delta would make "hold" and "the bounds clamped me" the same `0`,
/// which is the distinction an investigation needs.
pub(crate) enum Enum {
	/// Segments are used - split more eagerly.
	Decrease,
	/// The ratio sits in the dead band, or a bound blocks the move.
	Hold,
	/// Segments are ignored - only split very long chains.
	Increase,
}
