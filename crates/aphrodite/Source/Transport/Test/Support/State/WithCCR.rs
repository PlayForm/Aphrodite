//! `TestState` with a real in-memory CCR backend attached.

use headroom_core::ccr::backends::in_memory::InMemoryCcrStore;

use super::TestState;
use crate::{Configuration::Proxy::Mode::Enum as ProxyMode, Transport::State::Struct as AppState};

/// `test_state()` with a real (in-memory) CCR backend attached, since
/// `Compress` only compresses when `state.ccr` is `Some`.
///
/// `pub(crate)` (rather than private) so other in-crate test modules -
/// e.g. `Retrieve::tests` - can build a real `AppState` without
/// duplicating this ~40-field literal (report 05 T5 verification).
pub(crate) fn Fn() -> AppState {
	AppState {
		ccr:Some(std::sync::Arc::new(InMemoryCcrStore::with_capacity_and_ttl(
			1000,
			std::time::Duration::from_secs(300),
		))),
		Mode:ProxyMode::Token,
		..TestState()
	}
}
