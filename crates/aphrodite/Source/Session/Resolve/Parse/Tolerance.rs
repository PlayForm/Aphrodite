//! The marker grammar's tolerance policy, in one place.
//!
//! The grammar is a wire format the model also writes, so a document can contain
//! marker-shaped text that is not a usable reference. There are exactly four such cases,
//! each with one answer, and the answers are a POLICY rather than an accident of the
//! scanner - which is why they are stated here and implemented by one leaf each:
//!
//! - **Unterminated** - an opening delimiter with no closing one. The scan steps over
//!   the delimiter and keeps looking: the writer never finished emitting it, so guessing
//!   at its extent would resolve text nobody wrote.
//! - **Hashless** - a complete marker naming no hash. It is not an occurrence at all;
//!   the scan continues after it.
//! - **Reference** - a complete marker naming a hash. Emitted and resolved.
//! - **Unresolved** - a reference whose hash the store does not hold. Its ORIGINAL
//!   marker text stays in place, because a merely evicted or late entry can still heal
//!   (F1). This one is not a grammar question - it is answered by
//!   [`crate::Session::Resolve::Nested::Enum::Unresolved`], at the one site that resolves an
//!   occurrence.
//!
//! The first three are [`Enum`] and [`Classify::Fn`], which the scanner asks once per candidate
//! region. `Session::Resolve::Test::Tolerance` is the same table as executable cases, so a change
//! to any row has to be made in both places deliberately.
//!
//! What one marker-shaped region of a document turned out to be.

pub mod Classify;

/// The verdict on one candidate region of a document.
///
/// Every region that begins at an opening delimiter is exactly one of these, and each
/// answer is a decision about text the resolver did not write - which is why they are
/// named here rather than left implicit in the scanner's loop. See
/// [`crate::Session::Resolve::Parse::Tolerance`] for the policy these implement and for the fourth case
/// (a reference the store does not hold), which is not a grammar question.
pub(crate) enum Enum<'a> {
	/// A complete marker naming a hash: the scanner emits it and the walk resolves it.
	Reference { Marker:&'a str, Hash:&'a str, End:usize },
	/// A complete marker naming no hash (`<<<CCR:>>>`, `<<<CCR:|t|1>>>`): there is
	/// nothing to look up, so it is not an occurrence and the scan continues after it.
	Hashless { End:usize },
	/// An opening delimiter with no closing one: the writer never finished emitting it,
	/// so guessing at its extent would resolve text nobody wrote. The scan steps over
	/// the delimiter and keeps looking.
	Unterminated,
}

