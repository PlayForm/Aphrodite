//! Apply a closure to every registered session, and report what the sweep did.
//!
//! Compiled in every build, not just production: the sweep is the apply half of
//! the config watcher (`Session::Watcher::Apply`), and a sweep that only exists
//! in the runtime build cannot be exercised by a test. The watcher's own thread
//! spawn stays runtime-only; this leaf does not.
//!
//! The apply-to-every-session sweep, used by the config auto-reload watcher.

pub mod Report;

use std::sync::{Arc, Mutex};

use aphrodite::Session::State::Struct as AphroditeState;

use crate::Session::{
	Lock::{self, Outcome},
	Registry::Store::Static as Store,
};

/// Apply `f` to EVERY registered session under a BOUNDED lock, skipping
/// wedged sessions (an abandoned worker holds their mutex - a config reload
/// must never block the watcher; the reload reaches them on a later pass).
///
/// Answers with a [`Report::Struct`] of counts, not a `bool`: the caller can
/// then tell "every session turned auto-reload off" from "every session's lock
/// was unavailable" and from "no session was registered yet". See
/// `Report::Struct` for why that distinction is load-bearing.
///
/// The Arcs are cloned inside the registry guard's SCOPE so the registry lock is
/// released before contending on any session state mutex. A scope ends it, not a
/// `drop` call: `MutexGuard` is a `Drop` type that lives to the end of its scope,
/// so the scope is the thing that has to be right.
///
/// The registry acquisition is BOUNDED (fail-open): a wedged registry means the
/// sweep could not even enumerate, so it reports zero reach instead of blocking
/// the watcher. `Watcher::Continue` keeps watching on `Applied == 0`, which is
/// exactly the right answer for "could not look".
pub(crate) fn Fn(f:impl Fn(&mut AphroditeState)) -> Report::Struct {
	let Sessions:Vec<Arc<Mutex<AphroditeState>>> =
		match aphrodite::Runtime::Sync::Bounded::Fn(Store.get_or_init(|| Mutex::new(std::collections::HashMap::new()))) {
			None => return Report::Struct { Applied:0, Skipped:0, Reload:0 },
			Some(Guard) => Guard.values().cloned().collect(),
		};

	Sessions.into_iter().fold(
		Report::Struct { Applied:0, Skipped:0, Reload:0 },
		|mut Report, State| {
			match Lock::Fn(&State) {
				Outcome::Enum::Held(mut Guard) => {
					f(&mut Guard);

					Report.Applied += 1;
					Report.Reload += usize::from(Guard.Configuration.AutoReload);
				},
				// Wedged session: count it and move on (fail-open - it stays
				// degraded, and the caller decides whether that is a reason to
				// keep watching).
				Outcome::Enum::Wedged => Report.Skipped += 1,
			}

			Report
		},
	)
}
