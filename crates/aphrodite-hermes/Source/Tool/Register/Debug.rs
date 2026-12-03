//! `aphrodite_debug` - the dev-only per-session debug toggle.
//!
//! Flips the session-scoped flag file in the runtime home. Resolution is
//! root-session based (see `crate::Debug`): the CURRENT session's root id keys the
//! flag, so subagents inherit it and other sessions stay quiet. Pure Rust - the
//! customer-facing Python shim is untouched.
//!
//! Dev-only: gated behind `debug_assertions` so release dylibs register exactly
//! the 13 production tools (catalog validate rule 6 - the manifest declares 13; a
//! release dylib registering `aphrodite_debug` fails `hermes plugins validate` as
//! an undeclared tool). The debug-prefix/session-record machinery in
//! `crate::Debug` remains live in both profiles (it only activates on a flag
//! file).

use crate::Tool::Execute::Dispatch::Handler::Type as Handler;

/// The `aphrodite_debug` handler.
///
/// A missing `on` defaults to `true` - asking for the tool at all is the request
/// to turn debug on, and the schema documents that default.
pub(crate) fn Fn() -> (&'static str, Handler) {
	("aphrodite_debug", |Args| {
		let On = Args.get("on").and_then(|v| v.as_bool()).unwrap_or(true);

		match crate::Debug::Session::Set::Fn(On) {
			Ok((Session, Flag)) => {
				serde_json::json!({
					"status": "ok",
					"debug": On,
					"session": Session,
					"flag": Flag,
				})
			},
			Err(e) => serde_json::json!({"error": format!("{e:#}")}),
		}
	})
}
