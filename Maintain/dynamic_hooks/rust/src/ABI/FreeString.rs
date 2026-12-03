//! `aphrodite_free_string` - the single deallocator for every pointer this
//! dylib hands out.

use std::{ffi::CString, os::raw::c_char};

/// Free a string returned by any aphrodite_* function.
#[no_mangle]
pub extern "C" fn aphrodite_free_string(s:*mut c_char) {
	if s.is_null() {
		return;
	}
	unsafe {
		let _ = CString::from_raw(s);
	}
}
