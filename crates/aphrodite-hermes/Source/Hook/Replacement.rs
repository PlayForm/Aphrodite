//! Map a hook compression result to the value Hermes uses to replace output.
//!
//! The invisibility contract in code: the model must see the same kind of thing
//! for every compressed output - a natural CCR marker (plus its preview) that it
//! can retrieve by hash - and never the mechanism's own vocabulary. Returning
//! `null` is a pass-through (leave the original output untouched); returning a
//! string REPLACES it, so a wrong branch here either erases output or leaks
//! internals into the transcript.
//!
//! `Choice/` holds that contract as a value: one variant per outcome, one leaf per
//! outcome to detect it, `Resolve` for the lazy precedence chain, and this leaf
//! for the render.

pub mod Choice;

use serde_json::Value;

use crate::{
	Debug,
	Hook::Replacement::Choice::{Enum, Resolve},
};

/// Map a hook compression result to the value Hermes uses to replace output.
///
/// Hermes only honors a *string* return from `transform_tool_result` /
/// `transform_terminal_output` (first non-None string wins; non-strings pass
/// through). So this returns the resolved replacement as a string, and `null` for
/// `Passthrough` - leaving the original output untouched.
///
/// It renders and decides nothing: WHICH outcome applies is
/// `Choice::Resolve::Fn`'s decision, and this match is total over that value,
/// so a new outcome cannot reach Hermes without a rendering arm here.
///
/// Only the single-marker form carries the dev-only debug line, because it is the
/// one form where the model would otherwise see a bare marker with no account of
/// what the engine did. The quiet path (flag off) costs one stat() and returns the
/// marker unchanged.
pub(crate) fn Fn(Result:&Value, Session:&str) -> Value {
	match Resolve::Fn(Result) {
		Enum::Chain(Joined) => Value::String(Joined),
		Enum::Expanded(Text) => Value::String(Text.to_string()),
		Enum::Marker(Text) => {
			Value::String(match Debug::Log::Line::Fn(Result, Session) {
				Some(Line) => format!("{Line}\n{Text}"),
				None => Text.to_string(),
			})
		},
		Enum::Passthrough => Value::Null,
	}
}
