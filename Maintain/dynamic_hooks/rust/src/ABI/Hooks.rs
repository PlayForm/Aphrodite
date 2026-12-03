//! `aphrodite_hooks` - discovery of the hook names this dylib handles.

use std::{
	ffi::CString,
	os::raw::c_char,
};

/// Return JSON array of hook names this dylib handles.
/// Caller must free with aphrodite_free_string.
#[no_mangle]
pub extern "C" fn aphrodite_hooks() -> *mut c_char {
	CString::new(r#"["session_start","transform_tool_result","transform_terminal_output"]"#)
		.unwrap()
		.into_raw()
}
