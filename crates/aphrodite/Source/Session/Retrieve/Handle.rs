//! The `/retrieve` request handler.
//!
//! `Fn` is the order, `Lookup` is the two-store read and the store it answered from,
//! `Failure` is why a retrieve cannot serve and `Reply` is the one place a failure becomes a
//! response. Splitting them is what lets the handler read as the sequence it is rather than as
//! four copies of the same response envelope.
//!
//! The `/retrieve` handler: resolve, reassemble, filter, page, report progress.

pub mod Failure;
pub mod Lookup;
pub mod Reply;
pub mod Served;

use std::sync::Arc;

use axum::{
	extract::State,
	response::{IntoResponse, Json},
};

use crate::Transport::State::Struct as AppState;
use crate::Session::Retrieve::{
	Filter::Fn as Filter,
	Handle::{Failure, Lookup, Reply},
	Live::{Advance, Lookup::Fn as Reassemble},
	Page::{Mode, Render, Slice},
	Request::Struct as Request,
	Response::Struct as Response,
	Source,
};

/// Resolve a CCR marker hash back to its original content, optionally filtered by `query` and
/// paged by `offset`/`limit`.
///
/// The handler is a sequence of decisions, and every one of them is a value: where to read from
/// ([`Source::Parse::Fn`]), what the lookup answered and which store served it
/// ([`Lookup::Fn`]), what the window asked for ([`Mode::Parse::Fn`]) and what slicing
/// produced ([`Slice::Fn`]). It owns the ORDER and nothing else - the two stores, the
/// filter, the window and the progress each live in a leaf, so a change to any one of them does
/// not have to be read out of a 200-line function.
///
/// The order is the contract and does not move: resolve, reassemble a live container, narrow by
/// query, cut the window, then advance the container's progress with the byte count this
/// response actually served.
///
/// The container's reassembled content is TAKEN, not copied: the handler used to clone it out
/// of the lookup's answer and then keep the answer for its metadata, which copied the whole
/// container body on every retrieve of one. Destructuring the two facts costs nothing.
pub async fn Fn(State(state):State<Arc<AppState>>, Json(Body):Json<Request>) -> impl IntoResponse {
	let Source::Enum::Hash(hash) = Source::Parse::Fn(Body.hash.as_deref()) else {
		return Reply::Fn(&Failure::Enum::Missing);
	};

	let (Resolved, Served) = match Lookup::Fn(&state, &hash).await {
		Ok(Answer) => Answer,
		Err(Failure) => return Reply::Fn(&Failure),
	};

	// A live container's chunks are its authoritative store, so a container entry is served
	// from its own reassembly and a missing or malformed envelope degrades to the plain entry
	// (warn + degrade, never panic).
	let (Assembled, Meta) = match Reassemble(&state, &hash, &Resolved) {
		Some((Meta, Assembled)) => (Assembled, Some(Meta)),
		None => (Resolved, None),
	};

	let Mode = Mode::Parse::Fn(Body.Offset, Body.Limit);
	let Filtered = Filter(&Assembled, Body.Query.as_deref());
	let Outcome = match Slice::Fn(Filtered.as_ref(), &Mode) {
		Ok(Outcome) => Outcome,
		Err(Error) => return Reply::Fn(&Failure::Enum::Refused(Error)),
	};

	let Body = Render::Text::Fn(Filtered.as_ref(), &Outcome);
	let Truncated = Render::Truncated::Fn(&Outcome);
	let Bytes = Body.len();

	// Progress is advanced after slicing so the served window's byte count is known, and
	// written back so a later retrieve observes the accumulation.
	let Progress = Meta.map(|Meta| {
		let Advanced = Advance::Fn(&Mode, &Meta, Bytes);

		Advance::Write::Fn(&state, &hash, &Meta, Advanced.Arrived);

		Advanced
	});

	Json(Response {
		Found:true,
		Content:Some(Body),
		Source:Served.Wire().into(),
		error:None,
		Truncated,
		Progress,
	})
	.into_response()
}

