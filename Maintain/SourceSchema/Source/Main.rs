//! `source-schema` - a syntax-aware auditor for the structural invariants of
//! the reverse-relational `Source/` tree.
//!
//! ```text
//! cargo run --manifest-path Maintain/SourceSchema/Cargo.toml -- \
//!     --root crates/aphrodite/Source --root crates/aphrodite-hermes/Source \
//!     --format markdown|json \
//!     --audit declaration,collision,import,reachability
//! ```
//!
//! Exit code `1` when any audit reports a violation (or a file could not be
//! parsed), `0` otherwise. That exit code is the whole point: it is what CI reads.
//!
//! ## The six invariants
//!
//! | Audit | Question |
//! | --- | --- |
//! | `declaration` | does each module's `pub mod X;` set equal the child files on disk, with no duplicate? |
//! | `collision` | does a `use .. as X` bind a name a sibling `mod X` owns, or that another `use` binds? |
//! | `import` | does every `use` path and every fully-qualified body path resolve? |
//! | `reachability` | is every `.rs` file reachable from a target root by declaration alone? |
//! | `atomicity` | does each file hold one independent definition, or a documented exception? |
//! | `ownership` | does each definition sit in the context the product map assigns it? |
//!
//! `atomicity` also reports the class of every file it sees (`atomic`,
//! `with-relationships`, `schema-index`, `documented-exception`, `facade`,
//! `violation`, `root`), because a class census is the only evidence that the
//! zero is a real zero.
//!
//! `ownership` is **advisory**: placement judgement cannot be mechanised, so its
//! suspicions are printed and never counted in the exit code. CI does not select
//! it. `atomicity` is report-only in CI until every implementation-detail
//! exception is documented, which card A3 landed - see the workflow comment.
//!
//! ## What this is not
//!
//! A syntax parser is not a name resolver. The compiler is the final authority:
//! the job here is to fail *before* the compiler does, on the invariants the
//! compiler reports confusingly - E0428 and E0255 both arrive with a suggestion
//! that manufactures a second name for one definition.
//!
//! Known blind spots, each one a deliberate silence rather than a guess:
//!
//! - **Macros.** A module that invokes a macro at item level (`stateful!(..)`)
//!   can define names no parser sees, so an unresolved final segment there is
//!   not reported. The report states how many such modules the tree has.
//! - **`cfg`.** Every declaration counts, whether or not its gate is on. A
//!   module that only exists under a disabled feature is still declared.
//! - **Associated items.** `Struct::new`, `Enum::Variant` after a type name are
//!   accepted without checking the impl: an impl block is not an address.
//! - **Glob imports.** `use ..::*` can bring in a name the inventory cannot
//!   name, so an unknown *first* segment in such a module is not reported.
//! - **Cross-crate paths.** Only the crate name is checked, against the
//!   manifest's dependency list; nothing inside the dependency is visible.
//! - **`#[path]`.** Honoured for the module file; the module's child directory
//!   is then the file's stem. The audited tree uses no `#[path]`.
//!
//! `atomicity` and `ownership` were card A6's; both are implemented here.
//! `ownership` never fails the run by design.

// House style: module and item names are PascalCase (`Source/Audit/Declaration.rs`,
// `Fn`, `Struct`). The convention is the contract, so the lint is switched off
// crate-wide rather than renamed away at every declaration - the same gate
// `crates/aphrodite/Source/Library.rs` carries, for the same reason.
#![allow(non_snake_case)]

mod Audit {
	pub(crate) mod Atomicity;
	pub(crate) mod Collision;
	pub(crate) mod Declaration;
	pub(crate) mod Import;
	pub(crate) mod Ownership;
	pub(crate) mod Reachability;
}

mod Graph {
	pub(crate) mod Build;
	pub(crate) mod Resolve;
	pub(crate) mod Traverse;
}

mod Inventory;

/// The report record: one run's audits and their violations.
///
/// One definition. `Audit` and `Violation` are its parts - they exist only
/// inside a report, are constructed once and read by the two renderers - so they
/// live here, in the crate root, rather than in a file each.
mod Report {
	pub(crate) struct Violation {
		pub Audit:&'static str,
		pub Kind:&'static str,
		pub Path:String,
		pub Line:usize,
		pub Detail:String,
	}

	impl Violation {
		pub(crate) fn New(
			audit:&'static str,
			kind:&'static str,
			path:&std::path::Path,
			line:usize,
			detail:impl Into<String>,
		) -> Self {
			Self {
				Audit:audit,
				Kind:kind,
				Path:path.display().to_string(),
				Line:line,
				Detail:detail.into(),
			}
		}
	}

	pub(crate) struct Audit {
		pub Name:&'static str,
		pub Violations:Vec<Violation>,
		/// Per-file classification, for the audits that have one. Empty for the
		/// structural audits: a class census is atomicity's own answer.
		pub Classes:Vec<Class>,
	}

	/// One file's class, as `Audit::Atomicity` decided it.
	pub(crate) struct Class {
		pub Path:String,
		pub Class:&'static str,
		pub Definitions:usize,
		pub Children:usize,
	}

	pub(crate) mod JSON;
	pub(crate) mod Markdown;
}

mod Schema {
	pub(crate) mod Key;
	pub(crate) mod Operation;
	pub(crate) mod Relation;
	pub(crate) mod Subject;
}

use std::path::PathBuf;

const USAGE:&str = "\
source-schema - audit the structural invariants of an atomic Source/ tree

USAGE:
    source-schema --root <DIR> [--root <DIR> ..] [--format markdown|json]
                  [--audit declaration,collision,import,reachability]

OPTIONS:
    --root <DIR>       a crate's Source/ directory (repeatable, required)
    --format <FORMAT>  markdown (default) or json
    --audit <LIST>     comma-separated audits to run; default: the four
                       structural audits. `atomicity` classifies every file;
                       `ownership` is advisory and never changes the exit code.
    -h, --help         print this help

EXIT:
    0  no violation (an `ownership` suspicion alone is not a violation)
    1  at least one violation from a non-advisory audit, or a file could not
       be parsed
    2  the command line itself was wrong
";

const AUDITS:[&str; 4] = ["declaration", "collision", "import", "reachability"];

fn main() { std::process::exit(Fn()); }

fn Fn() -> i32 {
	let mut roots:Vec<PathBuf> = Vec::new();
	let mut format = "markdown".to_string();
	let mut audits:Vec<&'static str> = AUDITS.to_vec();

	let mut arguments = std::env::args().skip(1);
	while let Some(argument) = arguments.next() {
		match argument.as_str() {
			"--root" => {
				match arguments.next() {
					Some(value) => roots.push(PathBuf::from(value)),
					None => return Wrong("--root needs a path"),
				}
			},
			"--format" => {
				match arguments.next().as_deref() {
					Some("markdown") => format = "markdown".to_string(),
					Some("json") => format = "json".to_string(),
					Some(other) => return Wrong(&format!("unknown --format `{other}`")),
					None => return Wrong("--format needs a value"),
				}
			},
			"--audit" => {
				match arguments.next() {
					Some(value) => {
						let mut selected = Vec::new();
						for name in value.split(',').map(str::trim).filter(|name| !name.is_empty()) {
							match name {
								"declaration" => selected.push("declaration"),
								"collision" => selected.push("collision"),
								"import" => selected.push("import"),
								"reachability" => selected.push("reachability"),
								"atomicity" => selected.push("atomicity"),
								"ownership" => selected.push("ownership"),
								other => return Wrong(&format!("unknown --audit `{other}`")),
							}
						}
						if selected.is_empty() {
							return Wrong("--audit needs at least one name");
						}
						audits = selected;
					},
					None => return Wrong("--audit needs a value"),
				}
			},
			"-h" | "--help" => {
				print!("{USAGE}");
				return 0;
			},
			other => return Wrong(&format!("unknown argument `{other}`")),
		}
	}

	if roots.is_empty() {
		return Wrong("at least one --root is required");
	}

	let inventory = Graph::Build::Fn(&roots);
	let audits:Vec<Report::Audit> = audits
		.into_iter()
		.map(|name| Report::Audit { Name:name, Violations:Run(name, &inventory), Classes:Classes(name, &inventory) })
		.collect();

	match format.as_str() {
		"json" => println!("{}", Report::JSON::Fn(&inventory, &audits)),
		_ => print!("{}", Report::Markdown::Fn(&inventory, &audits)),
	}

	for error in &inventory.Errors {
		eprintln!("source-schema: {}: {}", error.File.display(), error.Detail);
	}

	// `ownership` is advisory: placement judgement cannot be mechanised, so its
	// suspicions are reported and never fail the run.
	let total:usize = audits
		.iter()
		.filter(|audit| audit.Name != "ownership")
		.map(|audit| audit.Violations.len())
		.sum();
	if total > 0 || !inventory.Errors.is_empty() { 1 } else { 0 }
}

fn Run(name:&'static str, inventory:&Inventory::Struct) -> Vec<Report::Violation> {
	match name {
		"declaration" => Audit::Declaration::Fn(inventory),
		"collision" => Audit::Collision::Fn(inventory),
		"import" => Audit::Import::Fn(inventory),
		"reachability" => Audit::Reachability::Fn(inventory),
		"atomicity" => Audit::Atomicity::Fn(inventory),
		"ownership" => Audit::Ownership::Fn(inventory),
		_ => Vec::new(),
	}
}

/// The per-file class census, for the audits that classify files.
fn Classes(name:&'static str, inventory:&Inventory::Struct) -> Vec<Report::Class> {
	match name {
		"atomicity" => Audit::Atomicity::Census(inventory),
		_ => Vec::new(),
	}
}

fn Wrong(problem:&str) -> i32 {
	eprintln!("source-schema: {problem}\n");
	eprint!("{USAGE}");
	2
}
