//! The Debug test battery: the timestamp shape, the level gate, the kv
//! sanitiser and the counter snapshot.
//!
//! Every test drives the logger through its public gate. Nothing here asserts
//! on file contents: the log destination is a per-session path under the
//! runtime home, and a test that wrote there would be writing into the user's
//! own history.

use crate::Runtime::Debug::{
	Level::{Enabled::Fn as Enabled, Set::Fn as SetLevel},
	Log::{At::Fn as LogAt, Sanitize::Fn as SanitizeKv},
	Metrics::Fn as MetricsJSON,
	Time::Fn as IsoTimestamp,
};

#[test]
fn Stamp() {
	let s = IsoTimestamp();
	// YYYY-MM-DDTHH:MM:SS.ffffffZ
	assert_eq!(s.len(), 27, "timestamp: {s}");
	assert!(s.ends_with('Z'));
	assert!(s.contains('T'));
	assert!(s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' && s.as_bytes()[10] == b'T');
}

#[test]
fn Quiet() {
	SetLevel(0);
	assert!(!Enabled());
	// level 0 must short-circuit before any file I/O: log_at(0, ...)
	// returns without touching the runtime home.
	LogAt(0, "test_off", &[("k", "v".to_string())]);
}

#[test]
fn Flatten() {
	assert_eq!(&*SanitizeKv("a\nb\r c"), "a b  c");
}

#[test]
fn Borrow() {
	// The common case allocates nothing: the sanitiser only builds a string when it
	// has a newline to replace.
	assert!(matches!(SanitizeKv("one line"), std::borrow::Cow::Borrowed(_)));
	assert!(matches!(SanitizeKv("two\nlines"), std::borrow::Cow::Owned(_)));
}

#[test]
fn Gate() {
	// The counter gate is what makes the instrumentation safe in a release build:
	// with the logger off, a bump must cost one atomic load and no write. Asserting
	// the snapshot is unchanged after a bump is the observable form of that.
	SetLevel(0);
	let Before = MetricsJSON();

	crate::Runtime::Debug::Count::Bump::Fn(crate::Runtime::Debug::Count::Enum::Warnings);
	crate::Runtime::Debug::Timing::Add::Fn(crate::Runtime::Debug::Timing::Enum::Render, 1_000);

	assert_eq!(
		MetricsJSON(),
		Before,
		"a disabled logger must not move a counter or a timing sample"
	);
}

#[test]
#[ignore = "asserts a fresh-process zero; the counters are process-global and cumulative, and a parallel test binary \
            cannot re-establish it"]
fn Reset() {
	SetLevel(0);
	let m = MetricsJSON();
	assert_eq!(m["markers_created"], 0);
	assert_eq!(m["retrieves"], 0);
}

#[test]
fn RootWedge() {
	// A wedged root-session slot must degrade, never block: an abandoned worker
	// holds this mutex on every `pre_llm_call`, so a plain `.lock()` here would
	// park the next turn. Both paths have a fail-open answer - the publish is
	// skipped, and the read falls through to `session.current`, which carries the
	// same id.
	let Slot = crate::Runtime::Debug::Root::Static.get_or_init(|| std::sync::Mutex::new(String::new()));
	let _Wedged = Slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

	let Start = std::time::Instant::now();
	crate::Runtime::Debug::Root::Store::Fn("probe-wedged-root");
	let Stored = Start.elapsed().as_millis();

	let ReadStart = std::time::Instant::now();
	crate::Runtime::Debug::Root::Current::Fn();
	let Read = ReadStart.elapsed().as_millis();

	assert!(
		Stored < 500,
		"a wedged slot must skip the publish within the bounded window, took {Stored}ms"
	);
	assert!(
		Read < 500,
		"a wedged slot must fall through to the file within the bounded window, took {Read}ms"
	);
}
