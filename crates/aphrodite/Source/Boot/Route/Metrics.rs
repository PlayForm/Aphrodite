//! `/metrics` - the Prometheus text exposition, as one ordered table.
//!
//! The document is a table of `Piece` values: each piece is either one counter
//! `Entry` (a name, a path into the stats document, and the shape of the number)
//! or the latency histogram. `Body` renders the table in order, so the set of
//! metrics this endpoint exposes is one list rather than a sequence of branches.
//!
//! Nothing here branches on a value: an absent member of the stats document
//! contributes no line, which is what the `Option` in `Entry::Line` carries.

pub mod Body;
pub mod Entry;
pub mod Histogram;
pub mod Kind;
pub mod Label;
pub mod Node {
	pub mod Find;
	pub mod Read;
}
pub mod Piece;
pub mod Table;

use std::sync::Arc;

use aphrodite::Transport::State::Struct as AppState;
use axum::{Router, http::StatusCode, routing::get};

/// `/metrics` - the statistics in Prometheus text format.
///
/// Restricted by the loopback + `Host` layer but exempt from the bearer gate:
/// a Prometheus scraper typically cannot be configured to send a token. It
/// exposes the same counters as `/stats`, which is NOT exempt - the difference is
/// that `/stats` also carries request history, and a scraper has no business
/// reading that.
pub fn Fn(State:&Arc<AppState>) -> Router<Arc<AppState>> {
	Router::new().route(
		"/metrics",
		get({
			let Shared = State.clone();
			move || {
				async move {
					let Stats = Shared.StatsJSON();
					(
						StatusCode::OK,
						[(axum::http::header::CONTENT_TYPE, "text/plain; version=0.0.4")],
						Body::Fn(&Stats),
					)
				}
			}
		}),
	)
}
