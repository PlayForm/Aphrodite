//! Invariant 2 - `Collision`: a `use .. as X` may not bind a name that a sibling
//! `mod X` already owns, and two imports may not bind the same name.
//!
//! The failure this catches is the one the compiler reports most confusingly:
//! `pub mod X;` puts `X` in the type namespace, a `use .. X::Enum as X` puts a
//! second `X` in the same namespace (E0255), and every `X::Variant` use site then
//! fails as E0573/E0531. The compiler's own suggestion - `as OtherX` - is a
//! second name for one definition, so the audit refuses it rather than repeating
//! it.
//!
//! A const, static or function lives in the value namespace and collides with no
//! module, which is why those aliases are legal and are not reported.

use std::collections::BTreeSet;

use crate::{Graph, Inventory, Report};

pub(crate) fn Fn(inventory:&Inventory::Struct) -> Vec<Report::Violation> {
	let mut violations = Vec::new();
	for (key, module) in &inventory.Modules {
		let modules = Siblings(inventory, key);

		for import in &module.Imports {
			let Some(alias) = &import.Alias else {
				continue;
			};
			if alias == "_" || !modules.contains(alias.as_str()) {
				continue;
			}
			// Only a type-namespace binding collides with a module. An unknown
			// (external) target is not our call - the compiler decides.
			match Graph::Resolve::NamespaceOf(inventory, key, &import.Segments) {
				Some(Graph::Resolve::Namespace::Type | Graph::Resolve::Namespace::Macro) => {
					violations.push(Report::Violation::New(
						"collision",
						"module",
						&import.Site.File,
						import.Site.Line,
						format!(
							"`use {} as {alias}` rebinds `{alias}`, which `mod {alias}` already owns in this scope",
							import.Segments.join("::")
						),
					))
				},
				_ => {},
			}
		}

		// Two imports binding one name are E0252 - unless they are `cfg`
		// alternatives, which is the one legal way to write the same name twice.
		let mut seen:Vec<(&str, &Inventory::Import)> = Vec::new();
		for import in &module.Imports {
			let Some(alias) = &import.Alias else {
				continue;
			};
			if import.Glob || import.Cfg.is_some() || alias == "_" {
				continue;
			}
			match seen.iter().find(|(name, _)| *name == alias.as_str()) {
				Some((_, previous)) => {
					if previous.Cfg.is_some() {
						continue;
					}
					violations.push(Report::Violation::New(
						"collision",
						"import",
						&import.Site.File,
						import.Site.Line,
						format!(
							"`use {} as {alias}` and `use {} as {alias}` both bind `{alias}` (first at line {})",
							import.Segments.join("::"),
							previous.Segments.join("::"),
							previous.Site.Line
						),
					));
				},
				None => seen.push((alias.as_str(), import)),
			}
		}
	}
	violations
}

/// The names a sibling module owns in this scope.
fn Siblings<'a>(inventory:&'a Inventory::Struct, key:&Inventory::ModuleKey) -> BTreeSet<&'a str> {
	let mut names:BTreeSet<&str> = BTreeSet::new();
	if let Some(module) = inventory.Modules.get(key) {
		for declaration in &module.Declarations {
			names.insert(declaration.Name.as_str());
		}
	}
	for (other, _) in &inventory.Modules {
		if other.0 == key.0 && other.1 == key.1 && other.2.len() == key.2.len() + 1 && other.2.starts_with(&key.2) {
			if let Some(last) = other.2.last() {
				names.insert(last.as_str());
			}
		}
	}
	names
}
