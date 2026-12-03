//! Encode a failure as `{"error": "..."}` for the caller.

use std::ffi::c_char;

use super::ToC::Fn as to_c_string;

/// Encode a failure as `{"error": "..."}` for the caller.
///
/// Every export's error path goes through here so the Python shim can branch
/// on one shape instead of guessing from free text.
pub(crate) fn Fn(msg:&str) -> *mut c_char { to_c_string(&serde_json::json!({"error": msg}).to_string()) }
