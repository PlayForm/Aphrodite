//! Which CCR type a terminal output deserves.
//!
//! Terminal outputs are often short and do not trigger the headroom
//! classifier's build-output pattern, so the marker lists below give cargo
//! output, test runs and shell traces meaningful previews instead of a generic
//! `text` label.
//!
//! Classify a terminal output into its CCR type.

pub mod Kind;
pub mod Resolve;

/// The CCR type for a non-empty terminal output.
///
/// It renders the resolved kind and decides nothing: `Resolve::Fn` owns the
/// order, and this match is total over that value, so a new kind cannot reach
/// the marker without a label here.
pub(crate) fn Fn(Output:&str) -> String {
	match Resolve::Fn(Output) {
		Kind::Enum::Failure => "terminal".to_string(),
		Kind::Enum::Build { Error: true } => "build_error".to_string(),
		Kind::Enum::Build { Error: false } => "build_output".to_string(),
		Kind::Enum::Detected => aphrodite::Content::Detect::Type::Fn(Output),
	}
}
