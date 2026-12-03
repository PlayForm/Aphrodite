//! The hook-name match: one file per arm.
//!
//! The dispatcher itself lives in this file and does nothing but route; each arm
//! owns the whole body for its hook, so a change to one hook's contract cannot
//! touch another's.

pub mod PostLLM;
pub mod PreLLM;
pub mod PreTool;
pub mod Start;
pub mod Terminal;
pub mod ToolResult;

use aphrodite::Session::State::Struct as AphroditeState;

use crate::{
	Hook::Call::Input::Struct,
	Session::With::Session::Fn as with_session,
};

/// Dispatch one hook call against its session's state.
///
/// `None` means the session's lock is wedged by an abandoned worker: the caller
/// MUST fail open. An unknown hook name is NOT `None` - it returns error JSON,
/// because that is a caller bug the model should see, not a wedged gateway.
///
/// Every arm is a file named for its hook in this directory, so the table below
/// is the only place a hook name maps to code and each arm's signature is the
/// routing contract: a new hook is a new file plus one line here.
pub(crate) fn Fn(Name:&str, Input:&Struct) -> Option<serde_json::Value> {
	with_session(&Input.Session, |State:&mut AphroditeState| -> serde_json::Value {
		match Name {
			// Accept both the canonical Hermes name and the legacy alias.
			"on_session_start" | "session_start" => Start::Fn(State, Input),
			"pre_tool_call" => PreTool::Fn(State, Input),
			"transform_tool_result" => ToolResult::Fn(State, Input),
			"transform_terminal_output" => Terminal::Fn(State, Input),
			"pre_llm_call" => PreLLM::Fn(State, Input),
			"post_llm_call" => PostLLM::Fn(State),
			_ => serde_json::json!({ "error": format!("unknown hook: {}", Name) }),
		}
	})
}
