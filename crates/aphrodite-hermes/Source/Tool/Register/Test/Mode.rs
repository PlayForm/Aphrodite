//! How much of the sample set the smoke test runs.

pub mod Resolve;

use crate::Tool::Register::Test::Sample::Const as SAMPLES;

/// The breadth of an `aphrodite_test` call.
///
/// Two modes rather than a free-form string because the mode decides a SLICE of
/// one list, and a caller cannot ask for "quick but the third sample".
pub(crate) enum Enum {
	/// The first sample only: the cheapest proof the store round-trips.
	Quick,
	/// Every sample: one per content family the compressor special-cases.
	Full,
}

impl Enum {
	/// The samples this mode runs, in report order.
	pub(crate) fn Samples(&self) -> &'static [(&'static str, &'static str)] {
		match self {
			Enum::Quick => SAMPLES.get(..1).unwrap_or(SAMPLES),
			Enum::Full => SAMPLES,
		}
	}
}
