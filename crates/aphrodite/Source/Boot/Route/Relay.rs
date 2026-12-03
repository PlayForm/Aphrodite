//! The bidirectional tool-relay route.

use std::sync::Arc;

use aphrodite::{Transport::State::Struct as AppState, Transport::Relay::Handle::Fn as Handle};
use axum::{Router, routing::post};

/// `/tool/relay` - a tool call the plugin hands to a client and waits on.
///
/// Restricted: a relay request causes an outbound callback, so an unauthenticated
/// caller could make this proxy emit traffic on its behalf.
pub fn Fn() -> Router<Arc<AppState>> { Router::new().route("/tool/relay", post(Handle)) }
