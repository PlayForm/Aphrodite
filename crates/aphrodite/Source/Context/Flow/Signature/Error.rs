//! FNV-1a signature of an error, built from its type and first message line.
//!
//! Line one only: distinct compiler errors differ there, so the signature
//! stays discriminating without over-matching. Hashing the whole message would
//! make every error unique - line numbers and paths change - and the
//! distinct-error count would stop meaning anything.

use crate::Context::Flow::Hash::Fn as Fnv1a;

/// FNV-1a signature of an error: `ErrorType` + first line of `ErrorMessage`
/// (P2/P7). Distinct compiler errors differ on line 1, so this stays
/// discriminating without over-matching.
pub fn Fn(ErrorType:Option<&str>, ErrorMessage:Option<&str>) -> u64 {
	let mut Buffer = String::new();
	Buffer.push_str(ErrorType.unwrap_or(""));
	Buffer.push('\u{1}');

	// An error with no message contributes nothing; one with a message contributes
	// its first line. The `Option` is the whole decision.
	ErrorMessage.into_iter().for_each(|Message| {
		Buffer.push_str(Message.lines().next().unwrap_or("").trim());
	});

	Fnv1a(Buffer.as_bytes())
}
