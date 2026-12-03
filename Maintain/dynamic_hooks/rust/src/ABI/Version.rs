//! `aphrodite_version` - the dylib's own version string.

use std::{ffi::CString, os::raw::c_char};

/// Get dylib version.
#[no_mangle]
pub extern "C" fn aphrodite_version() -> *mut c_char { CString::new(env!("CARGO_PKG_VERSION")).unwrap().into_raw() }
