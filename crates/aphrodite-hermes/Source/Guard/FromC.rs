//! Convert a caller-supplied C string pointer into an owned `String`.

use std::{
	ffi::CStr,
	os::raw::c_char,
};

/// Convert a caller-supplied C string pointer into an owned `String`, or an
/// empty string if `ptr` is null. Invalid UTF-8 is replaced lossily rather
/// than rejected, since a malformed argument should degrade gracefully, not
/// panic across the `extern "C"` boundary.
///
/// # Safety
/// `ptr`, if non-null, must point to a valid, NUL-terminated C string that
/// stays valid for the duration of this call (the standard `CStr::from_ptr`
/// contract). Every caller in this crate passes pointers received directly
/// from Hermes's C ABI call, which are expected to uphold that contract.
pub(crate) unsafe fn Fn(ptr:*const c_char) -> String {
	match ptr.is_null() {
		true => String::new(),
		false => {
			// SAFETY: `ptr` is non-null here, and per the safety contract of this
			// function it points to a valid, NUL-terminated C string that stays
			// valid for the duration of this call.
			unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
		},
	}
}
