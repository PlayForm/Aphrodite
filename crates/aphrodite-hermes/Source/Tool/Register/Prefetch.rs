//! `aphrodite_prefetch` - read and store files now, returning one marker each.

use crate::Tool::Execute::Dispatch::Handler::Type as Handler;

/// The `aphrodite_prefetch` handler.
///
/// F4/T5 (report 06): reads happen BEFORE the `with_shared` lock is taken, not
/// inside it - the session state is a single mutex shared by every hook and tool
/// call, so disk I/O held under it (network/USB-mounted paths, slow filesystems)
/// stalls every other concurrent hook for the duration of the read.
///
/// An empty `paths` array is rejected rather than returning an empty success: a
/// prefetch that loaded nothing is a caller mistake, and silence would read as
/// success.
pub(crate) fn Fn() -> (&'static str, Handler) {
	("aphrodite_prefetch", |Args| {
		let Paths:Vec<String> = Args
			.get("paths")
			.and_then(|v| v.as_array())
			.map(|Paths| Paths.iter().filter_map(|v| v.as_str().map(String::from)).collect())
			.unwrap_or_default();

		let Some(Paths) = (!Paths.is_empty()).then_some(Paths) else {
			return serde_json::json!({ "error": "paths is required" });
		};

		let Outcomes = aphrodite::Runtime::Prefetch::Read::Entry::Fn(&Paths);

		crate::Session::With::Shared::Fn(|State| aphrodite::Runtime::Prefetch::Insert::Fn(State, Outcomes))
	})
}
