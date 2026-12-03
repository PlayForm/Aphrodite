//! Opening the read-only view.
//!
//! Open the read-only view over a registry.

use crate::Runtime::Poll::Registry::{
	ReadFrom::Fn as ReadFrom,
	Reader::Struct as Reader,
	Struct as Registry,
};

/// The read-only view of `Self`.
pub(crate) fn Fn<'a>(This:&'a Registry<'_>) -> Reader<'a> { ReadFrom(This.Tasks) }
