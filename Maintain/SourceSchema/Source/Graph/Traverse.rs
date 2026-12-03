//! Physical path questions: where a declaration's file should be, and which
//! `.rs` files exist at all.
//!
//! Every path here is derived from a canonicalized root, so the sets the audits
//! compare are built from the same strings on both sides.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use crate::Inventory;

/// Every `.rs` file below `directory`, depth first, sorted.
pub(crate) fn Fn(directory:&Path) -> Vec<PathBuf> {
	let mut files = Vec::new();
	Descend(directory, &mut files);
	files.sort();
	files
}

fn Descend(directory:&Path, files:&mut Vec<PathBuf>) {
	let Ok(entries) = std::fs::read_dir(directory) else {
		return;
	};
	let mut paths:Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
	paths.sort();
	for path in paths {
		if path.is_dir() {
			Descend(&path, files);
		} else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
			files.push(path);
		}
	}
}

/// The file a `mod <name>;` declaration resolves to, or `None` when the
/// declaration names no file at all.
pub(crate) fn ChildFile(directory:&Path, name:&str, attribute:Option<&str>) -> Option<PathBuf> {
	if let Some(relative) = attribute {
		let candidate = directory.join(relative);
		return candidate.is_file().then_some(candidate);
	}
	let beside = directory.join(format!("{name}.rs"));
	if beside.is_file() {
		return Some(beside);
	}
	let nested = directory.join(name).join("mod.rs");
	nested.is_file().then_some(nested)
}

/// True when a declaration resolves to *both* `Name.rs` and `Name/mod.rs` -
/// E0761, and no other audit can see it because both files exist.
pub(crate) fn Ambiguous(directory:&Path, name:&str) -> bool {
	directory.join(format!("{name}.rs")).is_file() && directory.join(name).join("mod.rs").is_file()
}

/// The directory a module's children are resolved against.
pub(crate) fn ChildDirectory(directory:&Path, name:&str, file:&Path, attribute:bool) -> PathBuf {
	if attribute { file.with_extension("") } else { directory.join(name) }
}

/// The target root files of one crate. They are entry points, not declarations,
/// so the declaration audit must not call them undeclared.
pub(crate) fn TargetRoots(inventory:&Inventory::Struct, krate:usize) -> BTreeSet<PathBuf> {
	inventory.Roots[krate]
		.Targets
		.iter()
		.filter_map(|target| inventory.Modules.get(&target.Root).map(|module| module.File.clone()))
		.collect()
}

/// True when `directory` holds at least one `.rs` file at any depth.
pub(crate) fn HoldsSource(directory:&Path) -> bool { !Fn(directory).is_empty() }
