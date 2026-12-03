//! `aphrodite_hermes_dispatch_tool` - route a tool call by name.

use std::os::raw::c_char;

use crate::{
	Guard::{
		FromC::Fn as cstr_to_string,
		Panic::Fn as guarded,
		ToJSON,
	},
	Tool,
};

/// Dispatch an aphrodite tool call by name.
/// Returns JSON result string. Caller must free with
/// aphrodite_hermes_free_string.
#[unsafe(no_mangle)]
pub extern "C" fn aphrodite_hermes_dispatch_tool(tool_name:*const c_char, args_json:*const c_char) -> *mut c_char {
	let Name = unsafe { cstr_to_string(tool_name) };
	let Args = unsafe { cstr_to_string(args_json) };

	guarded(std::panic::AssertUnwindSafe(move || {
		let Payload = Tool::Execute::Dispatch::Fn(&Name, &Args);
		ToJSON::Fn(&Payload)
	}))
}
