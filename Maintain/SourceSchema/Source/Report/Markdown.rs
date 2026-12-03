//! The report as Markdown - the form a human reads in a card or a CI log.
//!
//! The table comes first and always lists every audit that ran, including the
//! ones with no violation: a zero that is not shown cannot be trusted.

use crate::{Inventory, Report};

pub(crate) fn Fn(inventory:&Inventory::Struct, audits:&[Report::Audit]) -> String {
	let mut text = String::new();
	text.push_str("# SourceSchema audit\n\n");

	for krate in &inventory.Roots {
		let targets:Vec<String> = krate
			.Targets
			.iter()
			.map(|target| {
				format!(
					"{} `{}`",
					match target.Kind {
						Inventory::Kind::Lib => "lib",
						Inventory::Kind::Bin => "bin",
					},
					target.Name
				)
			})
			.collect();
		text.push_str(&format!(
			"- `{}` - {} ({} target(s): {})\n",
			krate.Name,
			krate.Directory.display(),
			targets.len(),
			targets.join(", ")
		));
	}

	let files = inventory
		.Modules
		.values()
		.map(|module| module.File.clone())
		.collect::<std::collections::BTreeSet<_>>()
		.len();
	let definitions:usize = inventory.Modules.values().map(|module| module.Definitions.len()).sum();
	let declarations:usize = inventory.Modules.values().map(|module| module.Declarations.len()).sum();
	let imports:usize = inventory.Modules.values().map(|module| module.Imports.len()).sum();
	let references:usize = inventory.Modules.values().map(|module| module.References.len()).sum();
	text.push_str(&format!(
		"- {} file(s), {} module(s), {} definition(s), {} declaration(s), {} import(s), {} body path(s)\n\n",
		files,
		inventory.Modules.len(),
		definitions,
		declarations,
		imports,
		references
	));
	let generated = inventory.Modules.values().filter(|module| module.Generated).count();
	if generated > 0 {
		text.push_str(&format!(
			"- {generated} module(s) invoke an item-level macro: their generated names are invisible to a syntax \
			 parser, so an unresolved final segment in one of them is not reported.\n\n"
		));
	}

	text.push_str("| Audit | Violations |\n| --- | --- |\n");
	for audit in audits {
		text.push_str(&format!("| `{}` | {} |\n", audit.Name, audit.Violations.len()));
	}
	let total:usize = audits
		.iter()
		.filter(|audit| audit.Name != "ownership")
		.map(|audit| audit.Violations.len())
		.sum();
	text.push_str(&format!("\nTotal: **{total}**\n"));
	if audits.iter().any(|audit| audit.Name == "ownership") {
		text.push_str(
			"\n`ownership` is advisory: its suspicions are reported below and do not affect the exit code.\n",
		);
	}

	for audit in audits {
		if audit.Classes.is_empty() {
			continue;
		}
		let mut counts:std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
		for class in &audit.Classes {
			*counts.entry(class.Class).or_insert(0) += 1;
		}
		text.push_str(&format!("\n## `{}` classes\n\n| Class | Files |\n| --- | --- |\n", audit.Name));
		for (class, count) in counts {
			text.push_str(&format!("| `{class}` | {count} |\n"));
		}
	}

	for audit in audits {
		if audit.Violations.is_empty() {
			continue;
		}
		text.push_str(&format!("\n## `{}`\n\n", audit.Name));
		for violation in &audit.Violations {
			if violation.Line == 0 {
				text.push_str(&format!("- `{}` - {}: {}\n", violation.Path, violation.Kind, violation.Detail));
			} else {
				text.push_str(&format!(
					"- `{}:{}` - {}: {}\n",
					violation.Path, violation.Line, violation.Kind, violation.Detail
				));
			}
		}
	}

	if !inventory.Errors.is_empty() {
		text.push_str("\n## parse errors\n\n");
		for error in &inventory.Errors {
			text.push_str(&format!("- `{}` - {}\n", error.File.display(), error.Detail));
		}
	}

	text
}
