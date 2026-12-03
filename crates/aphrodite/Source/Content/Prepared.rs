//! A chain's artifacts, built before the session is touched.
//!
//! `Prepare.rs` is pure and `Apply.rs` is the only mutating leaf, so the split
//! decision and the store decision stay separable - and a caller that only
//! wants to know whether content is a chain never has to take the state lock.
//!
//! The batch is the unit of ownership: `Struct` closes its fields to this
//! module and derives its byte totals from its own segments, `Segment/` derives
//! each part's correlated artifacts from one text, `Claims.rs` names which
//! identity a batch reports to the split ledger, and `Apply.rs` consumes the
//! batch so it cannot be applied twice.

pub mod Apply;
pub mod Claims;
pub mod Prepare;
pub mod Segment;

/// Every artifact the split needs, and nothing that is not one.
///
/// It is a value rather than a sequence of stores because preparation and
/// application are separate decisions: the split is decided from the content
/// alone, and only a prepared batch is worth mutating state for. The two byte
/// totals are artifacts in their own right - the summary line the caller emits
/// is built from them, and recomputing them after the store would describe the
/// markers rather than the split.
///
/// The fields are closed to the module: a batch is built by [`Struct::Assemble`]
/// and consumed by `Prepared::Apply`, so no other code can fabricate a batch
/// whose totals disagree with its segments, or hand the same batch to two
/// apply calls. `Hook::Terminal::Plan::Split` carries it as an opaque token for
/// exactly that reason.
pub struct Struct {
	/// One entry per split part, in chain order.
	pub(in crate::Content::Prepared) Segments:Vec<Segment::Struct>,
	/// Bytes of segment text the markers replace.
	pub(in crate::Content::Prepared) OriginalBytes:usize,
	/// Bytes of marker text that replace them.
	pub(in crate::Content::Prepared) MarkerBytes:usize,
}

impl Struct {
	/// Assemble a batch from its segments, deriving the byte totals.
	///
	/// `None` is "not a chain": fewer than two non-empty parts means there is
	/// nothing to split, and a batch of one would be a marker that claims a
	/// split happened. Deriving the totals here is what makes them true by
	/// construction - there is no constructor that takes them from a caller.
	pub(in crate::Content::Prepared) fn Assemble(Segments:Vec<Segment::Struct>) -> Option<Struct> {
		(Segments.len() >= 2).then(|| {
			let OriginalBytes = Segments.iter().map(|Segment| Segment.Text.len()).sum();
			let MarkerBytes = Segments.iter().map(|Segment| Segment.Marker.len()).sum();

			Struct { Segments, OriginalBytes, MarkerBytes }
		})
	}
}
