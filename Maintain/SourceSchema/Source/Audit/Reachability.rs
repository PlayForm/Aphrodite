//! Invariant 4 - `Reachability`: every `.rs` file under a `Source/` root is
//! reachable from a target root by following declarations only.
//!
//! A file with no declaring parent is invisible to the compiler, so it can
//! accumulate silently: it is not a syntax error, it is not a dead-code warning,
//! it is simply never compiled. The shell script approximated this by searching
//! ancestor files for a matching module name; here the declaration graph is the
//! only authority.

use crate::{Graph, Inventory, Report};

pub(crate) fn Fn(inventory:&Inventory::Struct) -> Vec<Report::Violation> {
	let mut violations = Vec::new();
	for (index, krate) in inventory.Roots.iter().enumerate() {
		let reached:std::collections::BTreeSet<_> = inventory
			.Modules
			.iter()
			.filter(|(key, _)| key.0 == index)
			.map(|(_, module)| module.File.clone())
			.collect();
		for file in Graph::Traverse::Fn(&krate.Directory) {
			if reached.contains(&file) {
				continue;
			}
			violations.push(Report::Violation::New(
				"reachability",
				"orphan",
				&file,
				0,
				format!(
					"`{}` is reachable from no target root of `{}` by declaration",
					file.display(),
					krate.Name
				),
			));
		}
	}
	violations
}
