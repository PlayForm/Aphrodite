//! Each audit must still detect the historical failure it was written for.
//!
//! `declaration`, `collision` and `import` are fed the five snippets that
//! shipped at `aa9c5944`, byte for byte, inside the minimum declaring chain
//! needed to reach them - the auditor follows declarations, not file names, so a
//! snippet with no declaring parent would be an orphan instead of the failure
//! under test.
//!
//! `reachability` has no file to replay (the tree shipped no orphan), so its
//! fixture is synthetic and says so in the file itself.
//!
//! A green auditor that cannot reproduce the bug it was written for is not done.

// The fixtures and the tool speak the house style (`Fn`, `Enum`, `Struct`); the
// lint is switched off for the same reason it is off in the tool itself.
#![allow(non_snake_case)]

use std::{
	path::{Path, PathBuf},
	process::Command,
};

use serde_json::Value;

fn Run(fixture:&str) -> (Value, i32) {
	let root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("tests/fixtures")
		.join(fixture)
		.join("Source");
	let output = Command::new(Binary())
		.arg("--root")
		.arg(&root)
		.arg("--format")
		.arg("json")
		.output()
		.expect("run the auditor");
	let stdout = String::from_utf8_lossy(&output.stdout).to_string();
	let report:Value = serde_json::from_str(&stdout)
		.unwrap_or_else(|error| panic!("`{fixture}` did not print JSON: {error}\n{stdout}"));
	(report, output.status.code().unwrap_or(-1))
}

fn Binary() -> PathBuf { PathBuf::from(env!("CARGO_BIN_EXE_source-schema")) }

fn RunAudit(fixture:&str, audit:&str) -> (Value, i32) {
	let root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("tests/fixtures")
		.join(fixture)
		.join("Source");
	let output = Command::new(Binary())
		.arg("--root")
		.arg(&root)
		.arg("--format")
		.arg("json")
		.arg("--audit")
		.arg(audit)
		.output()
		.expect("run the auditor");
	let stdout = String::from_utf8_lossy(&output.stdout).to_string();
	let report:Value = serde_json::from_str(&stdout)
		.unwrap_or_else(|error| panic!("`{fixture}` did not print JSON: {error}\n{stdout}"));
	(report, output.status.code().unwrap_or(-1))
}

/// The class the audit recorded for one file, matched by path suffix.
fn Class(report:&Value, audit:&str, file:&str) -> String {
	let entry = report["audits"]
		.as_array()
		.expect("audits array")
		.iter()
		.find(|entry| entry["name"] == audit)
		.unwrap_or_else(|| panic!("audit `{audit}` is missing from the report"));
	entry["classes"]
		.as_array()
		.expect("classes array")
		.iter()
		.find(|class| class["path"].as_str().unwrap_or("").ends_with(file))
		.unwrap_or_else(|| panic!("`{file}` is missing from the {audit} class census"))["class"]
		.as_str()
		.expect("class")
		.to_string()
}

fn Count(report:&Value, audit:&str) -> usize {
	let entry = report["audits"]
		.as_array()
		.expect("audits array")
		.iter()
		.find(|entry| entry["name"] == audit)
		.unwrap_or_else(|| panic!("audit `{audit}` is missing from the report"));
	entry["count"].as_u64().expect("count") as usize
}

fn Details(report:&Value, audit:&str) -> String {
	let entry = report["audits"]
		.as_array()
		.expect("audits array")
		.iter()
		.find(|entry| entry["name"] == audit)
		.unwrap_or_else(|| panic!("audit `{audit}` is missing from the report"));
	entry["violations"]
		.as_array()
		.expect("violations array")
		.iter()
		.map(|violation| violation["detail"].as_str().unwrap_or("").to_string())
		.collect::<Vec<_>>()
		.join("\n")
}

/// `Session/Engine/Gate.rs` and `Session/Engine/Plan.rs` at `aa9c5944` each
/// declared their child module twice. `check-mod-declarations.py` passed both,
/// because both declarations resolved to a real file.
#[test]
fn DeclarationReportsTheDoubleDeclaration() {
	let (report, code) = Run("declaration");
	assert_eq!(Count(&report, "declaration"), 2, "{}", Details(&report, "declaration"));
	let details = Details(&report, "declaration");
	assert!(
		details.contains("`mod Resolve` is declared twice"),
		"Resolve was not reported:\n{details}"
	);
	assert!(
		details.contains("`mod Build` is declared twice"),
		"Build was not reported:\n{details}"
	);
	assert_eq!(code, 1);
}

/// `Content/Language.rs` at `aa9c5944` declared `Go`, `JS`, `Python` and `Rust`
/// and then imported all four by `use self::{..}`, rebinding each module name in
/// its own scope - four E0255s.
#[test]
fn CollisionReportsTheLanguageAliases() {
	let (report, code) = Run("collision-language");
	assert_eq!(Count(&report, "collision"), 4, "{}", Details(&report, "collision"));
	let details = Details(&report, "collision");
	for name in ["Go", "JS", "Python", "Rust"] {
		assert!(
			details.contains(&format!("`mod {name}` already owns")),
			"{name} was not reported:\n{details}"
		);
	}
	assert_eq!(code, 1);
}

/// `Content/Detect/XML.rs` at `aa9c5944` declared `Classify` and `Document` and
/// then imported both by their own names from inside the same module - the
/// nested-tree form the shell scripts never parsed.
///
/// Only `Document` is a collision, and that is the correct answer: measured with
/// `rustc` on this machine, `use ..::Enum as X` beside `mod X` is E0255 (both in
/// the type namespace) while `use ..::Fn as X` beside `mod X` compiles, because a
/// function binds the value namespace. The audit must reproduce that distinction
/// rather than count every self-named alias.
#[test]
fn CollisionReportsTheXMLAliases() {
	let (report, code) = Run("collision-xml");
	assert_eq!(Count(&report, "collision"), 1, "{}", Details(&report, "collision"));
	let details = Details(&report, "collision");
	assert!(
		details.contains("`mod Document` already owns"),
		"Document was not reported:\n{details}"
	);
	assert!(
		!details.contains("`mod Classify` already owns"),
		"Classify is a value-namespace binding and must not be reported:\n{details}"
	);
	assert_eq!(code, 1);
}

/// `Session/Marker/Format/Budget.rs` at `aa9c5944` imported
/// `self::Truncation::Enum` while no `Truncation` module was declared.
/// `check-use-paths.py` only inspected `use crate::` paths, so it was invisible.
#[test]
fn ImportReportsTheUndeclaredTruncation() {
	let (report, code) = Run("import");
	assert_eq!(Count(&report, "import"), 1, "{}", Details(&report, "import"));
	let details = Details(&report, "import");
	assert!(
		details.contains("`Truncation`") && details.contains("self::Truncation"),
		"self::Truncation was not reported:\n{details}"
	);
	assert_eq!(code, 1);
}

/// A file no module declares is never compiled. `check-orphan-modules.py`
/// approximated reachability by searching ancestor files for a matching name,
/// so a file whose whole directory was undeclared could still look declared.
#[test]
fn ReachabilityReportsTheUndeclaredFile() {
	let (report, code) = Run("reachability");
	assert_eq!(Count(&report, "reachability"), 1, "{}", Details(&report, "reachability"));
	assert!(
		Details(&report, "reachability").contains("Orphan.rs"),
		"Orphan.rs was not reported"
	);
	// The declaration audit sees the same file from the other side: it is in a
	// module's directory and no declaration names it.
	assert_eq!(Count(&report, "declaration"), 1);
	assert_eq!(code, 1);
}

/// The false-positive guard: a small conforming tree must report nothing, or the
/// four audits above prove only that the tool complains.
#[test]
fn CleanTreeReportsNoViolation() {
	let (report, code) = Run("clean");
	for audit in ["declaration", "collision", "import", "reachability"] {
		assert_eq!(Count(&report, audit), 0, "{audit}: {}", Details(&report, audit));
	}
	assert_eq!(report["total"].as_u64(), Some(0));
	assert_eq!(code, 0);
}

/// The three legitimate shapes, one fixture each. A zero is only evidence when
/// the class it was computed from is shown beside it.
#[test]
fn AtomicityClassesTheLegitimateShapes() {
	for (fixture, file, class) in [
		("atomicity-atomic", "Atomic.rs", "atomic"),
		("atomicity-relationships", "Subject.rs", "with-relationships"),
		("atomicity-schema-index", "Index.rs", "schema-index"),
		("atomicity-documented", "Detail.rs", "documented-exception"),
	] {
		let (report, code) = RunAudit(fixture, "atomicity");
		assert_eq!(
			Class(&report, "atomicity", file),
			class,
			"{fixture}: {}",
			Details(&report, "atomicity")
		);
		assert_eq!(Count(&report, "atomicity"), 0, "{fixture}: {}", Details(&report, "atomicity"));
		assert_eq!(code, 0, "{fixture}");
	}
}

/// A second independent definition with no `Implementation detail:` line is the
/// violation: `Const` is not a part of `Fn`, it is a definition that lost its
/// own file.
#[test]
fn AtomicityReportsTheUndocumentedDefinition() {
	let (report, code) = RunAudit("atomicity-violation", "atomicity");
	assert_eq!(Count(&report, "atomicity"), 1, "{}", Details(&report, "atomicity"));
	assert!(
		Details(&report, "atomicity").contains("`Helper` is a second independent definition beside `Const`"),
		"Helper was not reported as independent:\n{}",
		Details(&report, "atomicity")
	);
	assert_eq!(Class(&report, "atomicity", "Multi.rs"), "violation");
	assert_eq!(code, 1);
}

/// A declaration-only file whose doc does not claim the schema-index exception
/// is a facade, not an index: the class is decided by the file's own doc.
#[test]
fn AtomicityReportsTheUndocumentedFacade() {
	let (report, code) = RunAudit("atomicity-facade", "atomicity");
	assert_eq!(Count(&report, "atomicity"), 1, "{}", Details(&report, "atomicity"));
	assert!(
		Details(&report, "atomicity").contains("fold it into its parent's inline `mod` block"),
		"the facade repair was not named:\n{}",
		Details(&report, "atomicity")
	);
	assert_eq!(Class(&report, "atomicity", "Facade.rs"), "facade");
	assert_eq!(code, 1);
}

/// Ownership is advisory: it names both placement suspicions and still exits 0,
/// because placement judgement is not a mechanical gate.
#[test]
fn OwnershipIsAdvisoryAndStillReports() {
	let (report, code) = RunAudit("ownership", "ownership");
	let details = Details(&report, "ownership");
	assert_eq!(Count(&report, "ownership"), 2, "{details}");
	assert!(
		details.contains("`Rogue/` is not a context"),
		"unknown context not reported:\n{details}"
	);
	assert!(
		details.contains("`Parse/Git` is claimed under"),
		"duplicate address not reported:\n{details}"
	);
	assert_eq!(code, 0);
}
