//! The timing accumulators.
//!
//! `Enum` names the categories, `Sum` and `Samples` hold the sum and the sample
//! count per category, and `Add` is the only writer. Sum-and-count rather than
//! a running average: an average updated in place drifts and cannot be
//! re-derived, while a sum and a count give `MetricsJSON` the same answer at
//! any point in the session.

pub mod Add;
pub mod Samples;
pub mod Sum;

/// Timing categories - the length of both storage arrays.
///
/// Private to this family and checked against the enum below, so the sum array, the
/// count array and the discriminants cannot drift apart.
const Categories:usize = 4;

/// Both arrays hold exactly one slot per enum discriminant.
///
/// A compile-time assertion rather than a comment: a category added to the enum
/// without growing `Categories` fails to compile here, instead of indexing past the
/// end of an accumulator at the first `fetch_add`.
const _:() = assert!(Categories == Enum::Render as usize + 1);

/// Timing categories averaged in the metrics snapshot.
///
/// The discriminants index the accumulator arrays, exactly like the counter
/// enum: renumbering a variant moves its samples onto another category and the
/// snapshot then reports a plausible but wrong average.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Tool/terminal transform hook duration.
	ToolTransform = 0,
	/// Retrieval (`Resolve::Expand::Fn`) duration.
	Retrieve = 1,
	/// `Flow::build_turn_context` duration.
	PreTurn = 2,
	/// Template render duration.
	Render = 3,
}
