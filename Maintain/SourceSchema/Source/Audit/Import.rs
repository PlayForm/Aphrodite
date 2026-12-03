//! Invariant 3 - `Import`: every `use` path and every fully-qualified path in a
//! body resolves to a module or item that exists.
//!
//! The shell script only inspected `use crate::` paths, so `self::Truncation` -
//! a child module that was never declared - was invisible. Here `crate::`,
//! `self::`, `super::` and body paths all go through one resolver, and an
//! external crate name is checked against the manifest's dependency list.

use crate::{Graph, Inventory, Report};

pub(crate) fn Fn(inventory:&Inventory::Struct) -> Vec<Report::Violation> {
	let mut violations = Vec::new();
	for (key, module) in &inventory.Modules {
		// A glob import can bring a name into scope that the inventory cannot
		// name, so an unknown first segment is not proof of an error there.
		let glob = module.Imports.iter().any(|import| import.Glob);
		for import in &module.Imports {
			let text = Written(&import.Segments, import.Alias.as_deref(), import.Glob, import.Leading);
			match Graph::Resolve::Fn(inventory, key, &import.Segments) {
				Graph::Resolve::Outcome::Resolved => {},
				Graph::Resolve::Outcome::External { Crate } => {
					if glob {
						continue;
					}
					let krate = &inventory.Roots[key.0];
					if !krate.Dependencies.iter().any(|name| name == &Crate) {
						violations.push(Report::Violation::New(
							"import",
							"unknown-crate",
							&import.Site.File,
							import.Site.Line,
							format!("`{text}` names crate `{Crate}`, which `{}` does not depend on", krate.Name),
						));
					}
				},
				Graph::Resolve::Outcome::Unknown { Segment, Position } => {
					violations.push(Report::Violation::New(
						"import",
						"unresolved",
						&import.Site.File,
						import.Site.Line,
						format!(
							"`{text}` does not resolve: `{Segment}` (segment {}) is not a module or item in scope",
							Position + 1
						),
					));
				},
			}
		}

		for reference in &module.References {
			if let Graph::Resolve::Outcome::Unknown { Segment, Position } =
				Graph::Resolve::Fn(inventory, key, &reference.Segments)
			{
				violations.push(Report::Violation::New(
					"import",
					"unresolved",
					&reference.Site.File,
					reference.Site.Line,
					format!(
						"`{}` does not resolve: `{Segment}` (segment {}) is not a module or item in scope",
						reference.Segments.join("::"),
						Position + 1
					),
				));
			}
		}
	}
	violations
}

fn Written(segments:&[String], alias:Option<&str>, glob:bool, leading:bool) -> String {
	let mut text = String::new();
	if leading {
		text.push_str("::");
	}
	text.push_str(&segments.join("::"));
	if glob {
		text.push_str("::*");
	}
	if let Some(alias) = alias {
		text.push_str(" as ");
		text.push_str(alias);
	}
	text
}
