//! The number of timing categories - the length of both accumulator arrays.

#![allow(non_upper_case_globals)]

/// Timing categories - the length of both storage arrays.
///
/// Shared by `Sum` and `Samples`, and checked against the enum by the
/// compile-time assertion in `Timing.rs`, so the sum array, the count array and
/// the discriminants cannot drift apart.
pub(crate) const Const:usize = 4;
