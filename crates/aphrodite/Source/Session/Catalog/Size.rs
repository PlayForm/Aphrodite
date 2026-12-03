//! Human-readable byte sizes.
//!
//! `Classify.rs` decides the unit, `Unit.rs` names it, `Fn` (this file) renders it, and `Kilobyte.rs`
//! and `Megabyte.rs` are the two thresholds the classifier compares against. The
//! thresholds are leaves because the renderer divides by them: one number cannot be
//! the comparison floor in one place and a different divisor in another.

//! Byte-count rendering shared by both catalog surfaces.

pub mod Classify;
pub mod Kilobyte;
pub mod Megabyte;
pub mod Unit;

use self::{Classify, Kilobyte::Const as Kilobyte, Megabyte::Const as Megabyte, Unit};

/// Render a byte count as `B`, `KB` or `MB`.
///
/// Binary units (1024-based), one decimal for megabytes and none for kilobytes - the
/// same shape the catalog table and the `total_saved_human` field have always
/// reported, so a change here changes what an agent reads in both places at once.
///
/// The unit is decided by [`Classify::Fn`] and rendered here, so the divisor and
/// the suffix cannot disagree: `Megabytes` divides by a megabyte, `Kilobytes` by a
/// kilobyte, and the number in each arm is the number the classifier measured.
pub(crate) fn Fn(Bytes:usize) -> String {
	match Classify::Fn(Bytes) {
		Unit::Enum::Megabytes(Bytes) => format!("{:.1}MB", Bytes as f64 / Megabyte as f64),
		Unit::Enum::Kilobytes(Bytes) => format!("{:.0}KB", Bytes as f64 / Kilobyte as f64),
		Unit::Enum::Bytes(Bytes) => format!("{}B", Bytes),
	}
}
