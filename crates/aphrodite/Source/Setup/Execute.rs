//! Executing an installation plan.
//!
//! `Fn` is the interpreter: it matches a `Step` and calls the one leaf that performs
//! it. Every step is its own directory, so a step can be read, changed and reasoned
//! about without the others - and the order lives in the plan, not in the order of
//! statements in a function.

pub mod Apply;
pub mod Binary;
pub mod Configuration;
pub mod Directory;
pub mod Failure;
pub mod Plugin {
	//! Taking the plugin directory.
	//!
	//! One step, because the decision it encodes is one decision: the directory is either
	//! Hermes-owned (catalog install, report-only) or it is setup's to take.

	pub mod Directory;
}
pub mod Registration;
pub mod Report;

use crate::{
	Configuration::CLI::Setup::Struct as SetupArgs,
	Setup::Plan,
};

/// Perform every step of `Plan`, recording what completed.
///
/// The plan decides *what* runs and in what order; this function only decides *how*
/// each named step is carried out. A step that fails stops the run - the remaining steps
/// depend on it, and continuing would install a layout that no later step completed.
///
/// The failure carries the steps that already ran. `Completed` is pushed only after a
/// step returns `Ok`, and on failure that prefix travels in the error instead of being
/// dropped with it, so a run that stopped at step 6 of 9 can say which five artifacts
/// are on disk. There is no rollback: nothing here records what a step replaced, so
/// nothing here can undo one.
pub(crate) fn Fn(
	Plan:&Plan::Struct,
	Args:&SetupArgs,
) -> Result<Report::Struct, Failure::Struct> {
	Plan.Steps.iter().try_fold(
		Report::Struct { Completed:Vec::new(), Registration:None },
		|mut Report, Step| Apply::Fn(&mut Report, Step, Plan, Args).map(|()| Report),
	)
}
