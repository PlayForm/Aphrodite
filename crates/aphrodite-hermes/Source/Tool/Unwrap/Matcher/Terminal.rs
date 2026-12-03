//! The terminal envelope: `{"output": "...", "exit_code": N, ...}`.
//!
//! First in the chain by position, because a terminal result that also carries
//! an `error` string must classify by its output when the output is non-empty.
//! The empty-output case deliberately falls through to the `error` matcher
//! instead of aborting: a failed command with empty stdout IS its error text.
//!
//! Extract a terminal envelope's output.

pub mod Classify;

use serde_json::{Map, Value};

/// Extract the command output from a terminal envelope.
///
/// The prerequisite is checked FIRST and the payload is transformed LAST: an
/// `output` key with no `exit_code` beside it is a user payload that happens to
/// name one of its fields `output`, so the transform must not run for it.
pub(crate) fn Fn(Object:&Map<String, Value>) -> Option<(String, String)> {
	let Output = Object
		.get("output")
		.and_then(Value::as_str)
		.filter(|Output| !Output.is_empty())?;

	Object.get("exit_code")?;

	Some((Output.to_string(), Classify::Fn(Output)))
}
