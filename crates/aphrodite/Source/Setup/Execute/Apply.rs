//! One step of the plan.

use crate::{
	Configuration::CLI::Setup::Struct as SetupArgs,
	Setup::{
		Dylib::Copy::Fn as CopyDylibs,
		Execute::{Binary, Configuration, Directory, Failure, Plugin, Registration, Report},
		Plan,
		Plan::Step,
		Write::{BinaryVersion, InitPy, PluginYAML},
	},
};

/// Carry out one named step, recording it in `Report` only when it succeeded.
///
/// The report is what a failure carries: `map_err` moves the completed prefix out
/// of the report and into the failure, so the caller can say which artifacts are
/// on disk without this function having to thread a second accumulator.
pub(crate) fn Fn(
	Report:&mut Report::Struct,
	Step:&Step::Enum,
	Plan:&Plan::Struct,
	Args:&SetupArgs,
) -> Result<(), Failure::Struct> {
	let Outcome = match Step {
		Step::Enum::Create => Directory::Fn(&Plan.Context),
		Step::Enum::Prepare => Plugin::Directory::Fn(Plan),
		Step::Enum::Binary => Binary::Fn(&Plan.Context),
		Step::Enum::Dylib => CopyDylibs(&Plan.Context),
		Step::Enum::Configuration => Configuration::Fn(&Plan.Context, Args),
		Step::Enum::Manifest => PluginYAML::Fn(&Plan.Context, Args),
		Step::Enum::Loader => InitPy::Fn(&Plan.Context),
		Step::Enum::Pin => BinaryVersion::Fn(&Plan.Context),
		Step::Enum::Register => Registration::Fn().map(|Registered| Report.Registration = Some(Registered)),
	};

	Outcome.map_err(|Error| Failure::Struct { Completed:std::mem::take(&mut Report.Completed), Error })?;

	Report.Completed.push(*Step);

	Ok(())
}
