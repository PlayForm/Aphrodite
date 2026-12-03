//! The catch-all proxy handler's body: one request, start to finish.
//!
//! Split from `Fn` only so the request span can be entered with `Instrument`
//! (an async fn cannot hold an `Entered` guard across its awaits). The sequence
//! is: count the request, interpret the body once, log it in dev mode, answer it
//! from the cache when it may be, otherwise forward and respond.
//!
//! The interpretation happens before anything branches, and the cache decision
//! and the upstream client both read it - so a request can no longer be
//! streaming to one and cacheable to the other (D3).
//!
//! The cache lookup and the forward are the two arms of one `match`, not a
//! lookup followed by an early return: a hit IS the response and a bypass or a
//! miss both take the upstream road, so there is no third state to fall through.

pub mod Send;
pub mod Url;

use std::sync::{Arc, atomic::Ordering};

use axum::http::Method;
use bytes::Bytes;

use crate::Transport::Cache::Lookup::{Enum as CacheLookup, Resolve::Fn as LookupCache};
use crate::Transport::Log::Dev::Fn as DevLog;
use crate::Transport::Request::{
	Context::Struct as RequestContext,
	Semantics::Interpret::Fn as InterpretRequest,
};
use crate::Transport::State::Struct as AppState;
use crate::Transport::{
	Body::Truncate::Fn as Truncate,
	Handle::Proxy::Route::Send::Fn as SendUpstream,
};

pub(crate) async fn Fn(
	state:Arc<AppState>,
	Method:Method,
	path:axum::extract::OriginalUri,
	Headers:axum::http::HeaderMap,
	body:Bytes,
) -> axum::response::Response {
	state.RequestsTotal.fetch_add(1, Ordering::Relaxed);
	state.RequestBytes.fetch_add(body.len() as u64, Ordering::Relaxed);
	let Started = std::time::Instant::now();
	let RequestID = uuid::Uuid::new_v4().to_string();
	let ID = RequestID.get(..8).unwrap_or(&RequestID);

	// One interpretation of the body, produced before anything branches on it.
	let Semantics = InterpretRequest(path.path(), &body, state.APIKey.Expose());

	DevLog(state.Dev, || {
		let mut HdrLog = String::new();

		Headers.iter().for_each(|(Name, Value)| {
			// The header's own name decides its rendering: the one credential
			// header is redacted, every other one is printed truncated.
			let Rendered = match Name.as_str() {
				"authorization" => "  authorization: ***".to_string(),
				Header => format!("  {Header}: {}", Truncate(Value.to_str().unwrap_or("?"), 80)),
			};

			HdrLog.push_str(&Rendered);
			HdrLog.push('\n');
		});

		tracing::info!(
			ID = %ID,
			Method = %Method,
			path = %path.path(),
			BodyLength = body.len(),
			BodyKind = Semantics.Body.Kind(),
			Headers = %HdrLog,
			">>> REQ"
		);
	});

	let Context = RequestContext {
		State:&state,
		Method:&Method,
		Path:path.path(),
		ID,
		Started,
		Headers:&Headers,
		Semantics,
	};

	match LookupCache(&Context, std::time::Instant::now()) {
		CacheLookup::Hit(Cached) => Cached,
		// A miss names the key it looked under; a bypass has no key to name.
		// Both take the upstream road - the difference is already recorded by the
		// lookup itself.
		CacheLookup::Miss { Identity } => {
			// The digest is the identity's index - a short, stable handle for one
			// request, which is exactly what a dev log wants.
			DevLog(
				state.Dev,
				|| tracing::info!(ID = %ID, CacheKey = Identity.Key(), "<<< CACHE MISS"),
			);

			SendUpstream(&Context, &path, body).await
		},
		CacheLookup::Bypassed => SendUpstream(&Context, &path, body).await,
	}
}
