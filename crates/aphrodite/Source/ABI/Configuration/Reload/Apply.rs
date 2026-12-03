//! `Apply`: an assessment to session state, and the diagnostic to echo back.

use crate::{ABI::Configuration::Reload::Assessment::Enum as Assessment, Session::State::Struct as AphroditeState};

/// Apply an assessment and answer with the diagnostic the caller should see.
///
/// The four arms are the four situations, and the `None` arms are the three that
/// record nothing. That is what keeps "absent file", "omitted key" and
/// "successful reload" from all collapsing into "clear the error": none of them
/// clears it, and the type says so per variant rather than by a shared default.
///
/// The assessment is taken by value, so the invalid case produces exactly one
/// copy: the session keeps the clone and the response receives the original. The
/// previous `&Assessment` needed two clones for the same fan-out, because a
/// borrow cannot be moved.
pub(crate) fn Fn(State:&mut AphroditeState, Assessment:Assessment) -> Option<String> {
	match Assessment {
		Assessment::Ready { Enabled } => {
			State.Configuration.ContextEngineEnabled = Enabled;

			None
		},
		Assessment::Invalid { Diagnostic } => {
			State.Configuration.Error = Some(Diagnostic.clone());

			Some(Diagnostic)
		},
		Assessment::Omitted | Assessment::Unreadable => None,
	}
}
