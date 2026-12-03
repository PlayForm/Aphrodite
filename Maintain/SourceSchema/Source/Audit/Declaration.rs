//! Invariant 1 - `Declaration`: the set of `pub mod X;` declarations in a module
//! equals the set of child files and directories on disk, and no name is
//! declared twice in one scope.
//!
//! This is the invariant the shell script missed: it checked that each declared
//! file existed, so two `pub mod Resolve;` lines both passed. E0428 is the
//! compiler's answer, and its suggestion is the wrong repair.

use std::{collections::BTreeSet, path::Path};

use crate::{Graph, Inventory, Report};

pub(crate) fn Fn(inventory:&Inventory::Struct) -> Vec<Report::Violation> {
	let mut violations = Vec::new();
	for (key, module) in &inventory.Modules {
		// 1. One name, one declaration.
		let mut first:Vec<(&str, &Inventory::Site)> = Vec::new();
		for declaration in &module.Declarations {
			match first.iter().find(|(name, _)| *name == declaration.Name.as_str()) {
				Some((_, site)) => {
					violations.push(Report::Violation::New(
						"declaration",
						"duplicate",
						&declaration.Site.File,
						declaration.Site.Line,
						format!(
							"`mod {}` is declared twice in this scope (first at line {})",
							declaration.Name, site.Line
						),
					))
				},
				None => first.push((declaration.Name.as_str(), &declaration.Site)),
			}
		}

		// 2. Every declaration names a file, and only one.
		for declaration in &module.Declarations {
			if Graph::Traverse::Ambiguous(&module.Directory, &declaration.Name) {
				violations.push(Report::Violation::New(
					"declaration",
					"ambiguous",
					&declaration.Site.File,
					declaration.Site.Line,
					format!("`mod {}` resolves to both `{0}.rs` and `{0}/mod.rs`", declaration.Name),
				));
				continue;
			}
			if Graph::Traverse::ChildFile(&module.Directory, &declaration.Name, declaration.Path.as_deref()).is_none() {
				violations.push(Report::Violation::New(
					"declaration",
					"missing",
					&declaration.Site.File,
					declaration.Site.Line,
					format!(
						"`mod {}` names no file under `{}`",
						declaration.Name,
						module.Directory.display()
					),
				));
			}
		}

		// 3. Every file and directory is declared. The directory is shared by
		// every target of the crate (a lib root and a bin root can both declare
		// modules in `Source/`), so the declared set is the union.
		let declared = Declared(inventory, key.0, &module.Directory);
		let roots = Graph::Traverse::TargetRoots(inventory, key.0);
		let Ok(entries) = std::fs::read_dir(&module.Directory) else {
			continue;
		};
		let mut paths:Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
		paths.sort();
		for path in paths {
			let name = match path.file_stem().and_then(|stem| stem.to_str()) {
				Some(name) if path.is_file() => name.to_string(),
				_ => {
					match path.file_name().and_then(|name| name.to_str()) {
						Some(name) => name.to_string(),
						None => continue,
					}
				},
			};
			if path.is_file() && path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
				continue;
			}
			if declared.contains(&name) {
				continue;
			}
			if path.is_file() {
				if roots.contains(&path) {
					continue;
				}
				violations.push(Report::Violation::New(
					"declaration",
					"undeclared",
					&path,
					0,
					format!("`{}` is not declared by `{}`", name, module.File.display()),
				));
				continue;
			}
			if !Graph::Traverse::HoldsSource(&path) {
				continue;
			}
			if DirectlyHoldsRoot(&path, &roots) {
				continue;
			}
			violations.push(Report::Violation::New(
				"declaration",
				"undeclared",
				&path,
				0,
				format!(
					"directory `{name}` holds Rust files but is declared by no module in `{}`",
					module.Directory.display()
				),
			));
		}
	}
	violations
}

/// Every name declared by any target of `krate` that resolves children against
/// `directory`.
fn Declared(inventory:&Inventory::Struct, krate:usize, directory:&Path) -> BTreeSet<String> {
	let mut names = BTreeSet::new();
	for (key, module) in &inventory.Modules {
		if key.0 != krate || module.Directory != directory {
			continue;
		}
		for declaration in &module.Declarations {
			names.insert(declaration.Name.clone());
		}
		for (other, child) in &inventory.Modules {
			if other.0 != krate || other.1 != key.1 {
				continue;
			}
			if other.2.len() == key.2.len() + 1 && other.2.starts_with(&key.2) {
				if let Some(last) = other.2.last() {
					names.insert(last.clone());
				}
				let _ = child;
			}
		}
	}
	names
}

fn DirectlyHoldsRoot(directory:&Path, roots:&BTreeSet<std::path::PathBuf>) -> bool {
	let Ok(entries) = std::fs::read_dir(directory) else {
		return false;
	};
	entries.flatten().any(|entry| roots.contains(&entry.path()))
}
