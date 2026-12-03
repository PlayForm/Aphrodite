//! Invariant 5 - `Atomicity`: one file, one independent definition.
//!
//! Not every `.rs` file is an atomic definition, and a line count cannot decide.
//! Three classes are legitimate:
//!
//! - **atomic** - exactly one independent definition, and no child modules;
//! - **with-relationships** - one independent definition plus the declarations
//!   of its child modules (`Session/Store.rs`);
//! - **schema-index** - no independent definition at all: module declarations,
//!   visibility, `#[cfg]` and documentation (`Content.rs`). It is an exception
//!   only when the file's own `//!` doc says so, with a line beginning
//!   `Schema index:`; a declaration-only file without that line is a **facade**
//!   that belongs inline in its parent's `mod` block.
//!
//! Two structural entries are exempt rather than classified by item count: a
//! crate root (`Library.rs`, `Main.rs`) and an explicit test harness - a file
//! under a `Test` namespace, whose cases, fixtures and guard are one cohesive
//! unit and whose splitting would disturb test identity.
//!
//! Every module-level item beside the file's own definition is then one of:
//!
//! - an **inseparable constituent** - struct fields, enum variants, trait items,
//!   a complete trait impl, and several `#[cfg]` arms of one item. These are
//!   never counted as separate definitions: a variant is a part, and only one
//!   `cfg` arm exists per target. A file whose only item is one `impl` block is
//!   one atomic *implementation* unit; a `#[test]` case is a discovery
//!   identifier, so a file of test cases is one cohesive harness, not N
//!   definitions;
//! - an **implementation detail** - a const, static, type alias or private
//!   helper used by the one sibling definition. It stays, but only when the
//!   file's `//!` doc carries a line beginning `Implementation detail:` that
//!   names the item. An undocumented one is a violation, because the next
//!   reader cannot tell it from a definition that lost its file;
//! - a **violation** - a second independent definition. It gets its own
//!   `<Parent>/<Name>.rs` holding the kind name, and every call site names the
//!   leaf path. A re-export is a second name for one thing, at any visibility.
//!
//! The consumer decides, not the `pub` keyword: a definition referenced from
//! another file is independent even when it is private, and one referenced only
//! inside its own file is a detail candidate. A reference made through a module
//! alias (`use ..::Git as G; G::Fn`) is invisible to a syntax parser - a stated
//! blind spot, not a silent guess.
//!
//! The class of every file is reported even when it is fine: a zero that is not
//! shown cannot be trusted.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::{Graph, Inventory, Report};

/// One file's verdict.
pub(crate) struct Row {
	pub File:PathBuf,
	pub Class:&'static str,
	pub Definitions:usize,
	pub Children:usize,
	pub Violations:Vec<Report::Violation>,
}

/// The violations only - what the exit code reads.
pub(crate) fn Fn(inventory:&Inventory::Struct) -> Vec<Report::Violation> {
	Classify(inventory).into_iter().flat_map(|row| row.Violations).collect()
}

/// The class census - every file, including the conforming ones.
pub(crate) fn Census(inventory:&Inventory::Struct) -> Vec<Report::Class> {
	Classify(inventory)
		.into_iter()
		.map(|row| {
			Report::Class {
				Path:row.File.display().to_string(),
				Class:row.Class,
				Definitions:row.Definitions,
				Children:row.Children,
			}
		})
		.collect()
}

fn Classify(inventory:&Inventory::Struct) -> Vec<Row> {
	let mut rows = Vec::new();
	for (file, module) in Files(inventory) {
		let doc = Doc(&file);
		let children = Children(inventory, module);
		let definitions = Distinct(&module.Definitions);

		if Root(inventory, module) {
			rows.push(Row {
				File:file,
				Class:"root",
				Definitions:definitions.len(),
				Children:children,
				Violations:Vec::new(),
			});
			continue;
		}

		// An explicit test harness is a structural entry, not an ordinary leaf:
		// its cases, fixtures and guard are one cohesive unit, and splitting it
		// would disturb test identity and fixture behaviour. Every harness in
		// this tree lives under a `Test` namespace, which is the whole rule.
		if module.Key.2.iter().any(|segment| segment == "Test") {
			rows.push(Row {
				File:file,
				Class:"harness",
				Definitions:definitions.len(),
				Children:children,
				Violations:Vec::new(),
			});
			continue;
		}

		// An item-level macro (`stateful!(..)`) defines names no parser can see.
		// Reporting a count here would be a guess, and the tool does not guess.
		if module.Generated {
			rows.push(Row {
				File:file,
				Class:"generated",
				Definitions:definitions.len(),
				Children:children,
				Violations:Vec::new(),
			});
			continue;
		}

		if definitions.is_empty() {
			// A file whose recorded items are all test cases is one cohesive
			// test harness, not an empty facade: test identity is preserved, and
			// a harness is a structural entry like a crate root.
			if children == 0 && module.Impls == 0 && !module.Definitions.is_empty() {
				rows.push(Row { File:file, Class:"harness", Definitions:0, Children:0, Violations:Vec::new() });
				continue;
			}
			// A file whose only item is one `impl` block is one atomic
			// implementation unit: a trait impl is a constituent of the type it
			// implements, and an inherent impl's method name is the unit.
			if children == 0 && module.Impls == 1 {
				rows.push(Row {
					File:file,
					Class:"implementation",
					Definitions:0,
					Children:0,
					Violations:Vec::new(),
				});
				continue;
			}
			if children == 0 && module.Impls > 1 {
				let violation = Report::Violation::New(
					"atomicity",
					"independent",
					&file,
					0,
					format!(
						"`{}` holds {} `impl` blocks and no definition: each impl is its own unit, so one of them \
						 belongs in its own file",
						file.display(),
						module.Impls
					),
				);
				rows.push(Row {
					File:file,
					Class:"violation",
					Definitions:0,
					Children:0,
					Violations:vec![violation],
				});
				continue;
			}
			let class = if children > 0 && doc.SchemaIndex { "schema-index" } else { "facade" };
			let detail = if class == "schema-index" {
				format!(
					"`{}` declares {children} child module(s) and holds no definition",
					file.display()
				)
			} else if children > 0 {
				format!(
					"`{}` declares {children} child module(s) and holds no definition: fold it into its parent's \
					 inline `mod` block, or say `Schema index:` in its `//!` doc",
					file.display()
				)
			} else {
				format!("`{}` holds no definition and declares no child module", file.display())
			};
			let violations = if class == "schema-index" {
				Vec::new()
			} else {
				vec![Report::Violation::New("atomicity", class, &file, 0, detail)]
			};
			rows.push(Row { File:file, Class:class, Definitions:0, Children:children, Violations:violations });
			continue;
		}

		if definitions.len() == 1 {
			rows.push(Row {
				File:file,
				Class:if children > 0 { "with-relationships" } else { "atomic" },
				Definitions:1,
				Children:children,
				Violations:Vec::new(),
			});
			continue;
		}

		// More than one independent definition in one file. The canonical one is
		// the definition a consumer elsewhere names; failing that, the one that
		// carries the house-style kind name (`Fn`, `Const`, ...) - the path is
		// the name, so a semantic-named sibling is the deviation, not the entry.
		let referenced:Vec<bool> = definitions
			.iter()
			.map(|definition| Referenced(inventory, module, &definition.Name))
			.collect();
		let canonical = referenced
			.iter()
			.position(|referenced| *referenced)
			.or_else(|| definitions.iter().position(|definition| KindName(&definition.Name)))
			.or_else(|| {
				definitions.iter().position(|definition| {
					!matches!(
						definition.Kind,
						Inventory::DefinitionKind::Const
							| Inventory::DefinitionKind::Static
							| Inventory::DefinitionKind::Type
							| Inventory::DefinitionKind::Macro
					)
				})
			})
			.unwrap_or(0);

		let mut violations = Vec::new();
		for (index, definition) in definitions.iter().enumerate() {
			if index == canonical {
				continue;
			}
			let documented = doc.Detail(&definition.Name);
			if documented && !referenced[index] {
				continue;
			}
			let detail = if documented {
				format!(
					"`{}` is documented as an implementation detail but is referenced outside `{}`: a shared item is \
					 not a detail, give it its own `<Parent>/{}.rs`",
					definition.Name,
					file.display(),
					definition.Name
				)
			} else {
				format!(
					"`{}` is a second independent definition beside `{}`: extract it to `<Parent>/{}.rs`, or document \
					 it with an `Implementation detail:` line in the file's `//!` doc",
					definition.Name, definitions[canonical].Name, definition.Name
				)
			};
			violations.push(Report::Violation::New(
				"atomicity",
				if documented { "shared-detail" } else { "independent" },
				&definition.Site.File,
				definition.Site.Line,
				detail,
			));
		}

		let class = if violations.is_empty() { "documented-exception" } else { "violation" };
		rows.push(Row {
			File:file,
			Class:class,
			Definitions:definitions.len(),
			Children:children,
			Violations:violations,
		});
	}
	rows
}

/// One entry per physical file, in path order. A file declared by two targets
/// (a lib root and a bin root can share one) is the same bytes compiled twice;
/// auditing it twice would double every count.
fn Files<'a>(inventory:&'a Inventory::Struct) -> BTreeMap<PathBuf, &'a Inventory::Module> {
	let mut files = BTreeMap::new();
	for module in inventory.Modules.values() {
		if module.Inline {
			continue;
		}
		files.entry(module.File.clone()).or_insert(module);
	}
	files
}

fn Root(inventory:&Inventory::Struct, module:&Inventory::Module) -> bool {
	Graph::Traverse::TargetRoots(inventory, module.Key.0).contains(&module.File)
}

/// The distinct independent definitions of one module, in source order.
///
/// Two items with the same name and kind are the two `#[cfg]` arms of one item,
/// not two definitions - only one arm exists per target.
fn Distinct(definitions:&[Inventory::Definition]) -> Vec<&Inventory::Definition> {
	// A test case is a discovery identifier, not an independent definition: a
	// file of test cases is one cohesive harness.
	let mut ordered:Vec<&Inventory::Definition> = definitions.iter().filter(|definition| !definition.Test).collect();
	ordered.sort_by_key(|definition| definition.Site.Line);
	let mut seen:BTreeSet<(String, Inventory::DefinitionKind)> = BTreeSet::new();
	ordered
		.into_iter()
		.filter(|definition| seen.insert((definition.Name.clone(), definition.Kind)))
		.collect()
}

/// True when the name is one of the house-style kind names: the module path
/// supplies the semantic name, so this is the file's canonical export.
fn KindName(name:&str) -> bool {
	matches!(
		name,
		"Fn" | "Struct" | "Enum" | "Trait" | "Const" | "Static" | "Type" | "Union" | "Macro"
	)
}

/// The child modules this file declares, externally or inline.
fn Children(inventory:&Inventory::Struct, module:&Inventory::Module) -> usize {
	let mut names:BTreeSet<&str> = module
		.Declarations
		.iter()
		.map(|declaration| declaration.Name.as_str())
		.collect();
	for (key, child) in &inventory.Modules {
		if !child.Inline || child.File != module.File || key.1 != module.Key.1 || key.0 != module.Key.0 {
			continue;
		}
		if key.2.len() == module.Key.2.len() + 1 && key.2.starts_with(&module.Key.2) {
			if let Some(name) = key.2.last() {
				names.insert(name.as_str());
			}
		}
	}
	names.len()
}

/// True when a module in another file names this definition by its full path.
fn Referenced(inventory:&Inventory::Struct, module:&Inventory::Module, name:&str) -> bool {
	let mut address = module.Key.2.clone();
	address.push(name.to_string());
	for (key, other) in &inventory.Modules {
		if other.File == module.File {
			continue;
		}
		let found = other
			.Imports
			.iter()
			.map(|import| &import.Segments)
			.chain(other.References.iter().map(|reference| &reference.Segments))
			.any(|segments| Names(key.2.as_slice(), segments, &address));
		if found {
			return true;
		}
	}
	false
}

/// True when `segments`, written inside a module at `context`, spell `address`.
///
/// Only `crate::`, `self::` and `super::` are followed: a bare or aliased first
/// segment names a dependency, a local binding or a module alias, none of which
/// the syntax inventory resolves.
fn Names(context:&[String], segments:&[String], address:&[String]) -> bool {
	let (mut base, rest) = match segments.first().map(String::as_str) {
		Some("crate") => (Vec::new(), &segments[1..]),
		Some("self") => (context.to_vec(), &segments[1..]),
		Some("super") => {
			let mut base = context.to_vec();
			let mut index = 0;
			while index < segments.len() && segments[index] == "super" {
				if base.pop().is_none() {
					return false;
				}
				index += 1;
			}
			(base, &segments[index..])
		},
		_ => return false,
	};
	base.extend_from_slice(rest);
	base == address
}

/// The declarations a file's own `//!` doc makes about itself.
struct Doc {
	SchemaIndex:bool,
	Details:Vec<String>,
}

impl Doc {
	fn Detail(&self, name:&str) -> bool {
		self.Details.iter().any(|line| {
			line.split(|character:char| !character.is_alphanumeric() && character != '_')
				.any(|word| word == name)
		})
	}
}

fn Doc(file:&Path) -> Doc {
	let mut doc = Doc { SchemaIndex:false, Details:Vec::new() };
	let Ok(text) = std::fs::read_to_string(file) else {
		return doc;
	};
	for line in text.lines() {
		let trimmed = line.trim_start();
		if let Some(rest) = trimmed.strip_prefix("//!") {
			let content = rest.trim_start();
			if content.starts_with("Schema index:") {
				doc.SchemaIndex = true;
			}
			if content.starts_with("Implementation detail:") {
				doc.Details.push(content.to_string());
			}
			continue;
		}
		// The inner doc block ends at the first item; a blank line, an outer
		// comment or an inner attribute in between is still the same header.
		if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("#![") {
			continue;
		}
		break;
	}
	doc
}
