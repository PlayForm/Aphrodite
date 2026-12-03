//! `transform_terminal_output` - the preview line for terminal output.

use crate::JSON::Escape::Fn as escape_json;
use crate::JSON::Extract::Fn as extract_field;
use crate::Preview::Fn as classify;

pub(crate) fn Fn(args:&str) -> String {
	let content = extract_field(args, "content").unwrap_or_default();
	let preview = classify(&content);
	format!(r#"{{"status":"ok","preview":"{}"}}"#, escape_json(&preview))
}
