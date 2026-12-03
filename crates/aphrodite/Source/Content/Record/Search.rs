//! `path:line:` result parsing.
//!
//! Two producers read the same shape with genuinely different acceptance rules: a grep
//! hit needs a file-ish path, a search result does not. They share the parsed record and
//! the summary, and keep their own parser - collapsing them into one predicate would
//! silently move lines from one arm to the other.
//!
//! One recognised result line.

/// A result line reduced to its path and its line field.
///
/// Both halves are kept as text: the line field is numeric in every real result but the
/// preview prints it verbatim, and a non-numeric middle is the parser's problem, not the
/// renderer's. It is not a match: the matched text is never read, so a result whose
/// match spans several lines still yields exactly one record.
pub(crate) struct Struct {
	pub Path:String,
	pub Line:String,
}
