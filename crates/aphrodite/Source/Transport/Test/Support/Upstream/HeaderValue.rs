//! A header value built from a string the test knows is valid.

/// The header value for `s`; the tests only pass static, valid strings.
pub(crate) fn Fn(s:&str) -> axum::http::HeaderValue { axum::http::HeaderValue::from_str(s).unwrap() }
