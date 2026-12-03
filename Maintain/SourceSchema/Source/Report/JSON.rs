//! The report as JSON.
//!
//! The shape is fixed and flat so CI can read it without a schema:
//! `{"roots": [..], "files": n, "modules": n, "definitions": n, "audits": [{"name":
//! .., "classes": [{"path","class","definitions","children"}], "violations":
//! [{"kind","path","line","detail"}]}], "total": n, "errors": [..]}`.

use serde_json::{Value, json};

use crate::{Inventory, Report};

pub(crate) fn Fn(inventory:&Inventory::Struct, audits:&[Report::Audit]) -> String {
	let roots:Vec<Value> = inventory
		.Roots
		.iter()
		.map(|krate| {
			json!({
				"crate": krate.Name,
				"directory": krate.Directory.display().to_string(),
				"targets": krate.Targets.iter().map(|target| json!({
					"kind": match target.Kind {
						Inventory::Kind::Lib => "lib",
						Inventory::Kind::Bin => "bin",
					},
					"name": target.Name,
				})).collect::<Vec<_>>(),
			})
		})
		.collect();

	let audits_json:Vec<Value> = audits
		.iter()
		.map(|audit| {
			json!({
				"name": audit.Name,
				"count": audit.Violations.len(),
				"classes": audit.Classes.iter().map(|class| json!({
					"path": class.Path,
					"class": class.Class,
					"definitions": class.Definitions,
					"children": class.Children,
				})).collect::<Vec<_>>(),
				"violations": audit.Violations.iter().map(|violation| json!({
					"audit": violation.Audit,
					"kind": violation.Kind,
					"path": violation.Path,
					"line": violation.Line,
					"detail": violation.Detail,
				})).collect::<Vec<_>>(),
			})
		})
		.collect();

	let total:usize = audits.iter().map(|audit| audit.Violations.len()).sum();
	let report = json!({
		"roots": roots,
		"files": Files(inventory),
		"modules": inventory.Modules.len(),
		"definitions": inventory.Modules.values().map(|module| module.Definitions.len()).sum::<usize>(),
		"declarations": inventory.Modules.values().map(|module| module.Declarations.len()).sum::<usize>(),
		"imports": inventory.Modules.values().map(|module| module.Imports.len()).sum::<usize>(),
		"references": inventory.Modules.values().map(|module| module.References.len()).sum::<usize>(),
		"generated": inventory.Modules.values().filter(|module| module.Generated).count(),
		"audits": audits_json,
		"total": total,
		"errors": inventory.Errors.iter().map(|error| json!({
			"path": error.File.display().to_string(),
			"detail": error.Detail,
		})).collect::<Vec<_>>(),
	});
	serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
}

fn Files(inventory:&Inventory::Struct) -> usize {
	inventory
		.Modules
		.values()
		.map(|module| module.File.clone())
		.collect::<std::collections::BTreeSet<_>>()
		.len()
}
