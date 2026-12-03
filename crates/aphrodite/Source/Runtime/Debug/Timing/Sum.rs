//! The timing sum.

use std::sync::atomic::AtomicU64;

use super::Categories;

/// DEV-ONLY timing sums, in microseconds, per category.
///
/// Read together with the sample counts in `Samples` - a sum without its count
/// is not an average. Both arrays share the one length, `Categories`.
pub(crate) static Static:[AtomicU64; Categories] = [const { AtomicU64::new(0) }; Categories];
