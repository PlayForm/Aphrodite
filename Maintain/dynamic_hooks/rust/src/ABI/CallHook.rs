//! `aphrodite_call_hook` - dispatch a hook call by name.

use std::{
	ffi::{CStr, CString},
	os::raw::c_char,
};

use crate::Hook::SessionStart::Fn as on_session_start;
use crate::Hook::TerminalOutput::Fn as transform_terminal_output;
use crate::Hook::ToolResult::Fn as transform_tool_result;

/// Dispatch a hook call. Returns JSON result or error.
/// - hook_name: one of the strings from aphrodite_hooks()
/// - json_args: JSON object with hook-specific fields
/// Caller must free with aphrodite_free_string.
#[no_mangle]
pub extern "C" fn aphrodite_call_hook(hook_name:*const c_char, json_args:*const c_char) -> *mut c_char {
	// This fixture is the copy-paste template for third-party hook dylibs
	// (see the header comment above) - both null-checking pointers and
	// catch_unwind-guarding the call are load-bearing here: a template that
	// omits them teaches every dylib built from it the same UB/abort hazard.
	if hook_name.is_null() || json_args.is_null() {
		return CString::new(r#"{"error":"null argument"}"#).unwrap().into_raw();
	}
	let name = unsafe { CStr::from_ptr(hook_name) }.to_string_lossy().into_owned();
	let args = unsafe { CStr::from_ptr(json_args) }.to_string_lossy().into_owned();

	let result = std::panic::catch_unwind(|| {
		match name.as_ref() {
			"session_start" => on_session_start(&args),
			"transform_tool_result" => transform_tool_result(&args),
			"transform_terminal_output" => transform_terminal_output(&args),
			other => format!(r#"{{"error":"unknown hook: {}"}}"#, other),
		}
	})
	.unwrap_or_else(|_| r#"{"error":"panicked in aphrodite_call_hook"}"#.to_string());

	CString::new(result).unwrap().into_raw()
}
