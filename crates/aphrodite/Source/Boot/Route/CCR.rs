//! The CCR management routes.

use std::sync::Arc;

use aphrodite::{
	Transport::State::Struct as AppState,
	Transport::{
		Delete::CCR::Fn as HandleCCRDelete,
		Handle::Create::Fn as HandleCCRCreate,
		List::CCR::Fn as HandleCCRList,
		Reload::Configuration::Fn as HandleCCRReload,
	},
};
use axum::{
	Router,
	routing::{delete, get, post},
};

/// `/ccr/*` plus `/reload` - create, list, delete and reload stored entries.
///
/// All four mutate or expose stored session content, which is why they sit on the
/// restricted router and are gated twice: the loopback + `Host` check, then the
/// management bearer token when one is configured.
pub fn Fn() -> Router<Arc<AppState>> {
	Router::new()
		.route("/ccr/create", post(HandleCCRCreate))
		.route("/ccr/list", get(HandleCCRList))
		.route("/ccr/{hash}", delete(HandleCCRDelete))
		.route("/reload", post(HandleCCRReload))
}
