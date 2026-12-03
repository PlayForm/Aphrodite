//! `aphrodite_test` - the in-process compress/retrieve smoke test.
//!
//! The family is named for the tool (`aphrodite_test`); the module's own unit
//! tests live one level up in `Tool/Test/`, so the two never collide.
//!
//! `Sample` is the one sample list, `Mode/` decides how much of it a call runs,
//! and `Fn` performs the round trip.

pub mod Mode;
pub mod Sample;

use crate::{
	Health::Proxy::Fn as proxy_health,
	Tool::{Execute::Compress, Execute::Dispatch::Handler::Type as Handler},
};

/// The `aphrodite_test` handler.
///
/// The check is a real round trip through the session store, not a comparison of
/// the returned hash: it re-expands the marker and compares bytes, which is the
/// only assertion that catches a store/preview mismatch.
///
/// It is not hermetic - the samples it compresses stay in the caller's session, so
/// a test call adds catalogue rows. That is deliberate: it exercises the same path
/// a real compression takes.
pub(crate) fn Fn() -> (&'static str, Handler) {
	("aphrodite_test", |Args| {
		let Resolved = Mode::Resolve::Fn(Args);
		let Samples = Resolved.Samples();

		let mut Checks = Vec::new();
		let mut Passed = 0usize;

		crate::Session::With::Shared::Fn(|State| {
			Samples.iter().for_each(|(Content, Hint)| {
				let Info = Compress::Fn(State, Content, Hint, None);
				let Hash = Info["hash"].as_str().unwrap_or("");
				let Round = aphrodite::Session::Resolve::Expand::Fn(State, Hash);
				let Matched = Round.as_deref() == Some(*Content);

				// A round trip that matched is one more pass: the count is a
				// value, not a branch.
				Passed += usize::from(Matched);

				Checks.push(serde_json::json!({
					"type": Hint, "hash": Hash,
					"roundtrip": Matched,
				}));
			});
		});

		let Status = match Passed == Checks.len() {
			true => "ok",
			false => "fail",
		};
		let Label = match Resolved {
			Mode::Enum::Quick => "quick",
			Mode::Enum::Full => "full",
		};

		serde_json::json!({
			"mode": Label,
			"status": Status,
			"passed": Passed,
			"total": Checks.len(),
			"checks": Checks,
			"proxies": proxy_health(),
		})
	})
}
