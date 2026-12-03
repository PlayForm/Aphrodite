//! The get-or-create that seeds every session.

use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
};

use aphrodite::Session::State::Struct as AphroditeState;

use crate::{
	Configuration::Template,
	Session::Registry::{Fallback::Const as Fallback, Store::Static as Store},
};

/// The per-session state for `sid`, created on first use.
///
/// Gets-or-creates: a new session's state is a clone of
/// `Configuration::Template::Fn` (config-seeded in production, plain
/// defaults in test builds), so every session starts from the same config
/// without re-reading `aphrodite.toml`. An EMPTY `sid` resolves to
/// `Registry::Fallback::Const` - the key for tools and tests that carry no
/// session context.
///
/// Returns an owned `Arc` clone so the registry lock is dropped before the
/// caller contends on the session's state mutex.
///
/// The lookup and the insert are two SEQUENTIAL acquisitions, never a nested
/// one: the first answers the common case, and only a miss reaches the second.
/// That is what keeps the seed - a TOML load on first call, and the config
/// watcher's thread spawn - outside the registry lock, the one lock every
/// session in the gateway shares.
///
/// Both acquisitions are BOUNDED (fail-open): a wedged registry (an abandoned
/// worker holds it) hands back a THROWAWAY state seeded from the template
/// instead of blocking. The throwaway's mutation is discarded and the session is
/// simply not registered on this call - the same degradation `With::Shared::Fn` uses
/// for a wedged session lock, and far cheaper than parking every hook behind one
/// abandoned worker.
pub(crate) fn Fn(sid:&str) -> Arc<Mutex<AphroditeState>> {
	let Key = match sid {
		"" => Fallback,
		sid => sid,
	};

	let Registered = match aphrodite::Runtime::Sync::Bounded::Fn(Store.get_or_init(|| Mutex::new(HashMap::new()))) {
		None => return Arc::new(Mutex::new(Template::Fn().clone())),
		Some(Guard) => Guard.get(Key).cloned(),
	};

	match Registered {
		Some(State) => State,
		// A concurrent first call for the same key builds a second seed; the
		// loser's `Arc` is dropped by `or_insert`, which costs one clone of an
		// empty-at-seed-time state and changes no behaviour.
		None => {
			let Seed = Arc::new(Mutex::new(Template::Fn().clone()));

			let Some(mut Map) = aphrodite::Runtime::Sync::Bounded::Fn(Store.get_or_init(|| Mutex::new(HashMap::new())))
			else {
				// Wedged between the lookup and the insert: hand back the seed
				// rather than block. The session registers on a later call.
				return Seed;
			};

			Map.entry(Key.to_string()).or_insert(Seed).clone()
		},
	}
}
