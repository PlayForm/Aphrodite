//! Store the root session id, when it changed.

use crate::Runtime::Debug::Root::Static as RootSession;

/// Publish `Root` into the process-wide slot, and nothing else.
///
/// The store is conditional on the id actually changing: re-publishing the same
/// id would be a write every session start for a value that already matches, and
/// `LogPath` reads this slot on every log line.
///
/// Fail-open: the slot is acquired with a bounded lock (`Sync::Bounded::Fn`), so
/// a wedged slot skips this publish instead of parking the `pre_llm_call` hook
/// that called us. The skipped id is not lost - `Root::Current` falls back to the
/// `session.current` file the bridge persists, which is the same value this
/// would have stored.
pub fn Fn(Root:&str) {
	crate::Runtime::Sync::Bounded::Fn(RootSession.get_or_init(|| std::sync::Mutex::new(String::new())))
		.into_iter()
		.for_each(|mut Guard| {
			(*Guard != Root)
				.then_some(Root)
				.into_iter()
				.for_each(|Root| Guard.replace_range(.., Root));
		});
}
