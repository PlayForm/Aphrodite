//! Reporting the spec keys an existing configuration is missing.

pub(crate) mod Difference;

use std::path::Path;

use anyhow::Context;

use crate::Setup::Write::ConfigurationTemplate::Const as Template;

/// Compare a preserved `aphrodite.toml` against the shipped template and say
/// what it lacks.
///
/// Setup preserves an existing configuration - the operator's ports and tuning
/// live in it - so a release that adds a key would otherwise upgrade without it
/// and say nothing. This is a report, never an edit: the file belongs to the
/// operator, and `--force` is the only path that replaces it.
///
/// A file that does not parse is not this function's verdict; it is left to the
/// loader, which owns the parse failure and reports it on the next start.
pub(crate) fn Fn(path:&Path) -> anyhow::Result<()> {
	let Existing = std::fs::read_to_string(path)
		.with_context(|| format!("read the configuration {}", path.display()))?;
	let Missing = Difference::Fn(Template, &Existing);

	println!("  config kept: {}", path.display());

	match Missing.is_empty() {
		true => println!("  matches the shipped spec"),
		false => {
			println!("  {} spec key(s) missing: {}", Missing.len(), Missing.join(", "));
			println!("  regenerate with `aphrodite setup --force` (the existing file is backed up first)");
		},
	}

	Ok(())
}
