//! The input record the detector reads.

pub struct Struct<'a> {
	pub raw: &'a str,
	pub Total: usize,
}
