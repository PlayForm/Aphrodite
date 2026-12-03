//! Reporting the spec keys an existing configuration is missing.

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
	let Missing = Difference(Template, &Existing);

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

/// Keys the spec declares and the existing document does not.
pub(crate) fn Difference(Spec:&str, Existing:&str) -> Vec<String> {
	let Present:Vec<String> = Flat(Existing);

	Flat(Spec).into_iter().filter(|Key| !Present.contains(Key)).collect()
}

/// Every key of a document as a dotted path, one level deep.
///
/// One level is the whole surface this needs: `[compression]`, `[previews]`,
/// `[prompts]` and `[flow]` hold scalars, and the two-level form is what makes
/// `compression.code_multiplier` a name the operator can search for.
fn Flat(Document:&str) -> Vec<String> {
	let Table = match Document.parse::<toml::Table>() {
		Ok(Table) => Table,
		Err(_) => return Vec::new(),
	};

	Table
		.into_iter()
		.flat_map(|(Name, Value)| match Value {
			toml::Value::Table(Inner) => {
				Inner.into_iter().map(|(Key, _)| format!("{Name}.{Key}")).collect::<Vec<_>>()
			},
			_ => vec![Name],
		})
		.collect()
}
