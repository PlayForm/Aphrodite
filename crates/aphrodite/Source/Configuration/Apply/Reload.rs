//! Re-applying a document to a live session - every section it has authority over.
//!
//! Implementation detail: `Sequence` (constant) used only by `Reload`.

use super::super::Document::{Struct, Struct as Configuration};
use crate::{
	Configuration::Apply::Section::{ChainSplit, Debug, Engine, Flow, Prompt, Runtime, Template},
	Session::State::Struct as AphroditeState,
};

/// Every section a reload may touch - `Startup` without `Directive`.
///
/// A live session owns its directive set: `aphrodite_directive` swaps, adds and removes
/// entries at runtime, so a reload has no authority to re-discover the directory and
/// reseed `Directive::Active` from `[directives] active`. The absence of `Directive` here
/// IS that fix - there is nothing to snapshot and restore afterwards, because the reload
/// path cannot reach the field at all.
pub(crate) const Sequence:&[fn(&Configuration, &mut AphroditeState)] = &[
	Engine::Fn,
	Flow::Fn,
	Runtime::Fn,
	Debug::Fn,
	ChainSplit::Fn,
	Template::Fn,
	Prompt::Fn,
];

impl Struct {
	/// Re-apply the document to an existing `AphroditeState`, without directives.
	///
	/// A live session owns three things the document cannot know about: its
	/// directive set (swapped and extended at runtime by `aphrodite_directive`), its
	/// CCR store and its telemetry. `Apply::Startup::Fn` would re-probe the directives
	/// directory and reseed `Directive::Active` from `[directives] active`, silently
	/// resetting the model's directive selection mid-session.
	///
	/// The old shape of this was snapshot-and-restore: take `Directive::Loaded` and
	/// `Directive::Active` out, run the startup pass, put them back. That worked, but
	/// it meant the reload path *possessed* the authority to replace them and then
	/// undid it - one refactor away from losing the restore and one copy-paste away
	/// from restoring the wrong pair. Here the authority is absent instead: the
	/// sequence this runs simply has no `Directive` step, so there is nothing to
	/// undo.
	///
	/// `Configuration::Error` is still recorded, because a broken file must be visible
	/// to `AphroditeStats` on every path that applied it.
	pub fn Reload(&self, State:&mut AphroditeState) {
		State.Configuration.Error = self.ParseFailure.clone();

		Sequence.iter().for_each(|Apply| Apply(self, State));
	}
}
