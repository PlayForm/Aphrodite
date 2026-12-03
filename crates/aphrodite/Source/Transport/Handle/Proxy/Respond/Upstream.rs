//! Extract the upstream head, then branch exactly once.
//!
//! The status counters are recorded here because this is the only place both
//! interpreters pass through with the status in hand. The delivery branch is
//! the whole point of the split: one side must never buffer a stream and the
//! other must never stream a buffered body, so the two are separate functions
//! with separate accounting rather than two arms of a large `match`.

use std::sync::atomic::Ordering;

use axum::response::Response;

use crate::Transport::Request::Context::Struct as RequestContext;
use crate::Transport::{
	Handle::Proxy::Respond::{
		Buffered::Fn as RespondBuffered,
		Status::{Classify::Fn as ClassifyStatus, Enum as ResponseStatus},
		Stream::Fn as RespondStream,
	},
	Upstream::{
		Head::Extract::Fn as ExtractHead,
		Media::{Classify::Fn as ClassifyMedia, Enum as UpstreamMedia},
	},
};

/// Record the status class, then hand the response to its interpreter.
pub(crate) async fn Fn(Context:&RequestContext<'_>, Response:reqwest::Response) -> Response {
	let Head = ExtractHead(&Response);

	match ClassifyStatus(Head.Status) {
		ResponseStatus::ServerError => {
			Context.State.UpstreamErrors5xx.fetch_add(1, Ordering::Relaxed);
		},
		ResponseStatus::ClientError => {
			Context.State.UpstreamErrors4xx.fetch_add(1, Ordering::Relaxed);
		},
		ResponseStatus::Other => {},
	};

	match ClassifyMedia(Head.ContentType.as_ref()) {
		UpstreamMedia::EventStream => RespondStream(Context, Head, Response),
		UpstreamMedia::Buffered => RespondBuffered(Context, Head, Response).await,
	}
}
