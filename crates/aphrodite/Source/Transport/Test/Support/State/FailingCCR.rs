//! `TestState` with a CCR backend whose writes fail.

use super::TestState;
use crate::{
	Configuration::Proxy::Mode::Enum as ProxyMode,
	Transport::{State::Struct as AppState, Test::Support::Store::Struct as FailingStore},
};

/// `TestState` with a CCR backend whose writes fail, so the error branches of
/// the store path are exercised without a real SQLite file.
pub(crate) fn Fn() -> AppState {
	AppState {
		ccr:Some(std::sync::Arc::new(FailingStore)),
		Mode:ProxyMode::Token,
		..TestState()
	}
}
