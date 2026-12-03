//! Hand a Rust string to the caller as an owned C string.

use std::{
	ffi::CString,
	os::raw::c_char,
};

/// Hand a Rust string to the caller as an owned C string.
///
/// The allocation is reclaimed ONLY by `aphrodite_hermes_free_string`
/// (`CString::from_raw`); freeing it any other way - `libc::free`, a
/// different allocator - is an invalid free. An interior NUL makes the
/// conversion fail, which yields a null pointer rather than a truncated
/// string: the caller sees "no result", never a silently mangled one.
pub(crate) fn Fn(s:&str) -> *mut c_char {
	CString::new(s).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut())
}
