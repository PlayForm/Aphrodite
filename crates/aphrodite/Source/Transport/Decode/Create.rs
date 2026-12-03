//! Decode the request body.
//!
//! The content type decides which shape is attempted, and a failure to match it
//! is a rejection rather than a fallback: a body that said `application/json`
//! and is not JSON gets a 400 naming the parse error, and a body that is not
//! UTF-8 gets a 400 saying so, because neither can be stored as content the
//! model could later read.

pub mod Body;

use bytes::Bytes;

use crate::Transport::{
	Create::{Rejection::Enum as CreateRejection, Request::Struct as CreateRequest},
	Decode::Create::Body::Enum as DecodedBody,
};

/// Decode the body according to its declared content type.
pub(crate) fn Fn(ContentType:&str, Body:&Bytes) -> Result<DecodedBody, CreateRejection> {
	// The declared content type is the value that decides which decoder runs: a
	// `json` body is parsed structurally, anything else is carried as text, and
	// only the chosen decoder is ever evaluated.
	match ContentType
		.contains("json")
		.then(|| serde_json::from_slice::<CreateRequest>(Body))
	{
		Some(Parsed) => {
			Parsed
				.map(DecodedBody::Json)
				.map_err(|e| CreateRejection::InvalidJson(format!("invalid JSON: {e}")))
		},
		None => {
			String::from_utf8(Body.to_vec())
				.map(DecodedBody::Opaque)
				.map_err(|_| CreateRejection::InvalidUtf8)
		},
	}
}
