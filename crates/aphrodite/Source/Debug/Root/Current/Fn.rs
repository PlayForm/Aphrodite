//! `Current`: the in-process id, or the persisted one.

use crate::Debug::{Path::Runtime::Fn::Fn as Runtime, Root::Const::RootSession};

/// Resolve the current root session id: the in-process static, falling back
/// to the `session.current` file the bridge persists across restarts.
///
/// The file fallback is what makes a freshly started process log into the
/// SAME per-session file as the process that started it; dropping it would
/// scatter one session's history across one file per process. An empty result
/// is a legitimate answer (no session yet) - the caller decides what that
/// means, not this function.
///
/// Fail-open: a wedged static (an abandoned worker holds it) falls straight
/// through to the file instead of blocking. A debug-logging read must never
/// block a turn, and the file carries the same id in every case this could have
/// answered from the static.
///
/// The block is load-bearing: the guard is released before the fallback runs, so
/// the file read never happens while the session-id mutex is held. `and_then` on
/// a value the acquisition already produced keeps that boundary visible - the
/// closure cannot capture `Guard` because `Guard` no longer exists by then.
pub fn Fn() -> String {
	let InProcess = crate::Sync::Bounded::Fn(RootSession.get_or_init(|| std::sync::Mutex::new(String::new())))
		.and_then(|Guard| (!Guard.is_empty()).then(|| Guard.clone()));

	InProcess.unwrap_or_else(|| {
		std::fs::read_to_string(Runtime().join("session.current"))
			.ok()
			.map(|s| s.trim().to_string())
			.unwrap_or_default()
	})
}
