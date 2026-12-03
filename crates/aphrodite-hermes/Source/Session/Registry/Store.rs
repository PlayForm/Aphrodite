//! The process-global registry itself.

use std::{
	collections::HashMap,
	sync::{Arc, Mutex, OnceLock},
};

use aphrodite::Session::State::Struct as AphroditeState;

/// The registry itself. A static mutex with poison recovery: every caller holds
/// it for a HashMap lookup/insert and nothing more.
///
/// Nothing may block inside this lock - not a TOML load, not a thread spawn -
/// because it is the one lock every session in the gateway shares. See
/// `Session::Registry::Get::Fn`, which builds a new session's seed OUTSIDE it.
///
/// It is acquired with a BOUNDED lock (`Runtime::Sync::Bounded::Fn`): an abandoned worker
/// that still holds it must degrade the lookup to a throwaway state, never park
/// every hook in the gateway behind it.
pub(crate) static Static:OnceLock<Mutex<HashMap<String, Arc<Mutex<AphroditeState>>>>> = OnceLock::new();
