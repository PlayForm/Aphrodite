//! The timing sample counts.

use std::sync::atomic::AtomicU64;

use super::Categories;

/// DEV-ONLY timing sample counts, per category (the divisor for `Sum::Static`).
pub(crate) static Static:[AtomicU64; Categories] = [const { AtomicU64::new(0) }; Categories];
