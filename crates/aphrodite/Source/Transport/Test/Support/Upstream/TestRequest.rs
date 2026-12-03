//! The extractor tuple one proxy handler receives, built from a path and a body.

use std::sync::Arc;

use axum::http::Method;
use bytes::Bytes;

use crate::Transport::{Body::Capped::Struct as CappedBody, State::Struct as AppState};

pub(crate) fn Fn(
	State:Arc<AppState>,
	path:&str,
	body:&'static str,
) -> (
	axum::extract::State<Arc<AppState>>,
	Method,
	axum::extract::OriginalUri,
	axum::http::HeaderMap,
	CappedBody,
) {
	(
		axum::extract::State(State),
		Method::POST,
		axum::extract::OriginalUri(format!("http://x{path}").parse().unwrap()),
		axum::http::HeaderMap::new(),
		CappedBody(Bytes::from_static(body.as_bytes())),
	)
}
