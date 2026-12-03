//! The entry definition, plus one detail it owns.
//!
//! Implementation detail: `Const` is the cap `Fn` applies, it has no consumer
//! outside this file, and it is not a definition that lost its own file.

pub const Const:usize = 4;

pub fn Fn() -> usize { Const }
