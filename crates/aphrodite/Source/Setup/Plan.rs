//! Deciding what a setup run will do, before it does anything.

pub mod Build;
pub mod Ownership;
pub mod Step;

use std::path::PathBuf;

use crate::Setup::Run::Context::Struct as SetupContext;

/// An inspectable installation plan.
///
/// Building one performs no writes: it resolves the two homes, hashes the running
/// binary, classifies the plugin directory, and produces the ordered step list. A
/// caller can therefore read - or print - exactly what a run would touch before it
/// touches anything.
///
/// `Ownership` replaced a pair of booleans (`CatalogInstall` and
/// `RemoveStaleSymlink`). The pair could describe a catalog install that also had a
/// stale symlink to remove - a state that cannot exist - and it could not describe
/// "the path is there and I could not tell what it is", which is the case where the
/// wrong answer writes into a directory setup does not own.
///
/// It is not a transaction log and it does not make the run reversible. Rollback
/// would need a journal of what each step replaced and a backup policy for it, and
/// neither exists; a plan says what will happen, not how to undo it.
pub(crate) struct Struct {
	/// The two resolved homes plus this binary's identity.
	pub Context:SetupContext,
	/// Who owns the plugin directory, and therefore what setup may do with it.
	pub Ownership:Ownership::Enum,
	/// The ordered steps, already filtered by the ownership decision.
	pub Steps:Vec<Step::Enum>,
	/// The configuration this run preserves, when there is one and `--force` was
	/// not given.
	///
	/// It is a value rather than a re-check of `Path::exists` at the end of the
	/// run: the file the plan saw is the file the report is about, and asking
	/// again after the steps have run would answer about whatever is there by
	/// then.
	pub Preserved:Option<PathBuf>,
}
