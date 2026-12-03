//! `aphrodite-dynamic`: the reference dynamic-hook dylib.
//!
//! The crate root is a declaration index and the test battery. `ABI/` holds
//! one file per exported `aphrodite_*` symbol - the symbol name is the
//! contract `Maintain/dynamic_hooks/python/adapter.py` binds with `ctypes`, so
//! those leaves keep their exported identifier instead of taking the
//! house-style `Fn`. `Hook/` holds one file per hook implementation,
//! `Preview` the classifier that renders the preview line, and `JSON/` the
//! zero-dependency field reader and escaper the two transforms share.

// House style: module directories and item names are PascalCase (`Fn`), the
// convention the rest of the workspace uses. The snake_case lint is switched
// off crate-wide rather than renamed away at every declaration.
#![allow(non_snake_case)]

pub mod ABI;

mod Hook;
mod JSON;
mod Preview;

// ── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
	use super::*;
	use std::ffi::{CStr, CString};

	use crate::ABI::CallHook::aphrodite_call_hook;
	use crate::ABI::FreeString::aphrodite_free_string;
	use crate::ABI::Hooks::aphrodite_hooks;
	use crate::JSON::Extract::Fn as extract_field;
	use crate::Preview::Fn as classify;

	#[test]
	fn test_hooks_list() {
		let hooks = unsafe { CStr::from_ptr(aphrodite_hooks()) }.to_string_lossy();
		assert!(hooks.contains("session_start"));
		assert!(hooks.contains("transform_tool_result"));
		assert!(hooks.contains("transform_terminal_output"));
	}

	#[test]
	fn test_call_unknown_hook() {
		let r = aphrodite_call_hook(CString::new("bogus").unwrap().as_ptr(), CString::new("{}").unwrap().as_ptr());
		let out = unsafe { CStr::from_ptr(r) }.to_string_lossy();
		assert!(out.contains("unknown hook"));
		aphrodite_free_string(r);
	}

	#[test]
	fn test_call_session_start() {
		let r = aphrodite_call_hook(
			CString::new("session_start").unwrap().as_ptr(),
			CString::new(r#"{"session_id":"abc"}"#).unwrap().as_ptr(),
		);
		let out = unsafe { CStr::from_ptr(r) }.to_string_lossy();
		assert!(out.contains("dylib loaded"));
		aphrodite_free_string(r);
	}

	#[test]
	fn test_call_transform_tool_result() {
		let r = aphrodite_call_hook(
			CString::new("transform_tool_result").unwrap().as_ptr(),
			CString::new(r#"{"content":"error: broke\nline2","tool_name":"test"}"#)
				.unwrap()
				.as_ptr(),
		);
		let out = unsafe { CStr::from_ptr(r) }.to_string_lossy();
		assert!(out.contains("[error:"));
		aphrodite_free_string(r);
	}

	#[test]
	fn test_classify_error() {
		let r = classify("error: something broke\nline 2");
		assert!(r.starts_with("[error:"));
	}

	#[test]
	fn test_extract_field() {
		let j = r#"{"content":"hello world","tool":"test"}"#;
		assert_eq!(extract_field(j, "content"), Some("hello world".into()));
		assert_eq!(extract_field(j, "tool"), Some("test".into()));
		assert_eq!(extract_field(j, "missing"), None);
	}
}
