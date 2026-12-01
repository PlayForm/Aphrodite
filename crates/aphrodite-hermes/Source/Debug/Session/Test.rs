//! The last-seen-session battery: the in-process slot and its fail-open reader.
//!
//! `State` is private to this module, so the wedge probe has to live here - and
//! that is the right home anyway: it is a probe about `Session`'s own slot, not
//! about the logging pass.

use crate::Debug::Session::{Last, State::Current};

// ── Wedged session slot: the in-process id is unavailable, so the reader must
// fall through to the persisted file inside the bounded window. The file is
// seeded first and the writers are serialised behind the test guard, so the
// assertion is about the FALLBACK, not about which test wrote last. ──
#[test]
fn probe_wedged_session_slot_falls_back_to_the_file() {
	let _Guard = crate::Session::Guard::Fn::test_guard();

	let Persisted = crate::Debug::Runtime::Fn::Fn().join("session.current");
	let Previous = std::fs::read_to_string(&Persisted).ok();
	std::fs::write(&Persisted, "probe-wedged-slot").expect("seed session.current");

	let Slot = Current.get_or_init(|| std::sync::Mutex::new(String::new()));
	let _Wedged = Slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

	let Start = std::time::Instant::now();
	let LastSeen = Last::Fn::Fn();
	let Elapsed = Start.elapsed().as_millis();

	assert_eq!(LastSeen, "probe-wedged-slot", "a wedged slot must answer with the persisted id");
	assert!(
		Elapsed < 500,
		"a wedged slot must fall through within the bounded window, took {Elapsed}ms"
	);

	// Restore the file: a session-less tool or hook that falls back to `Last`
	// must not be pointed at this probe's seed.
	match Previous {
		Some(Text) => {
			let _ = std::fs::write(&Persisted, Text);
		},
		None => {
			let _ = std::fs::remove_file(&Persisted);
		},
	}
}
