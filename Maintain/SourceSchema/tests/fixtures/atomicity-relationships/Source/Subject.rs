//! One canonical definition plus the declaration of its child module: the
//! with-relationships class. `Subject/Child.rs` is a real subordinate of this
//! file, not a second definition of it.

pub mod Child;

pub fn Fn() -> usize { Child::Fn() }
