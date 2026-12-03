//! One builtin directive: its name and its embedded prose.
//!
//! The pair is a value rather than a `(String, String)` tuple because the two
//! strings are not interchangeable: `Name` becomes the file stem the core loader
//! derives the directive's name from, and `Content` is the prose written
//! verbatim. A tuple lets a caller swap them and still compile.

/// A directive as the core crate embeds it.
///
/// `Content` is the `.md` source compiled into the core crate with
/// `include_str!`, unchanged: this value carries data, and nothing here parses,
/// normalises or re-renders it.
pub(crate) struct Struct {
	/// The directive's name - the file stem the core loader reads back.
	pub(crate) Name:String,
	/// The embedded prose, byte-for-byte.
	pub(crate) Content:String,
}
