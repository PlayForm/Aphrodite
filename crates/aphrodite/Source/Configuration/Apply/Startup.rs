//! Applying a whole document at startup - every section, directives included.
//!
//! Implementation detail: `Sequence` (constant) used only by `Startup`.

use super::super::Document::{Struct, Struct as Configuration};
use crate::{
	Configuration::Apply::Section::{ChainSplit, Debug, Directive, Engine, Flow, Prompt, Runtime, Template},
	Session::State::Struct as AphroditeState,
};

/// Every section, in the order the configuration has always been applied.
///
/// `Directive` runs before `Template` and `Prompt`, and a few sections seed values the
/// next one reads (`ChainSplit::Floor` from `ChainSplit::Minimum`, `Directive::Active`
/// from the loaded set), so the order is a contract rather than a preference.
///
/// This list is the whole difference between a startup pass and a reload: `Reload`
/// is this list without `Directive`. The order is data so the two can be compared, and so
/// a section cannot be applied in one pass and silently skipped in the other by accident.
pub(crate) const Sequence:&[fn(&Configuration, &mut AphroditeState)] = &[
	Engine::Fn,
	Flow::Fn,
	Runtime::Fn,
	Debug::Fn,
	ChainSplit::Fn,
	Directive::Fn,
	Template::Fn,
	Prompt::Fn,
];

impl Struct {
	/// Load the whole document into an `AphroditeState` - the startup pass.
	///
	/// Every knob resolves through `Resolve` (override → env → TOML → default) and
	/// every section runs, because a session that has just been created owns
	/// nothing yet: its directive set is discovered here and nowhere else.
	///
	/// Two consequences are deliberate and easy to break:
	///
	/// - A found-but-broken `aphrodite.toml` does NOT fail here. It has already
	///   degraded to defaults in `Load`; this only copies the recorded reason onto
	///   `state.config_error` so `AphroditeStats` can say "defaults in effect
	///   (parse failed)" instead of looking unconfigured.
	/// - Missing `directives/` directories do not fail either - the builtin set is
	///   substituted, with a warning naming every probed path.
	///
	/// This is not the reload path: a live session already owns its directive set,
	/// and re-running this against one would overwrite it. That is what
	/// `Apply::Reload::Fn` exists for.
	pub fn Startup(&self, State:&mut AphroditeState) {
		State.Configuration.Error = self.ParseFailure.clone();

		Sequence.iter().for_each(|Apply| Apply(self, State));
	}
}
