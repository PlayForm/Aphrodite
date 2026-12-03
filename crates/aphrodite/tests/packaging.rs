//! Packaging guard.
//!
//! `cargo publish` never checks that the files referenced by `include_str!`
//! actually ship in the uploaded tarball - it only validates the manifest
//! (that a lib/bin target exists). The v1.3.8 release was un-installable
//! because `exclude = ["*.md"]` stripped the builtin directive `.md` files,
//! which `Source/Context/Directive/Embedded.rs` embeds via `include_str!`. Local
//! `cargo build`/`cargo test` passed because the files exist in the checkout;
//! only a build of the *packaged tarball* (what `cargo install` consumes)
//! reveals the break.
//!
//! This test shells out to `cargo package --list` (the real tarball contents)
//! and asserts every `include_str!` target in `Source/Context/Directive/Embedded.rs` is
//! present. It runs in `cargo test`, so CI's `Test` job catches regressions
//! before any publish. A `build.rs` cannot do this reliably: it runs against
//! the checkout (files present) and is skipped under `cargo publish --no-verify`.

// House style: module directories and item names are PascalCase
// (`Source/Preview/Detector/mod.rs`, `Struct`, `Fn`). The convention is the
// contract, so the snake_case module lint is switched off crate-wide rather
// than renamed away at every declaration.
#![allow(non_snake_case)]
// House style: every branch is a `match`, even when one arm is empty, so a
// debug statement can be added to that arm without restructuring the decision.
// That is the opposite of `single_match`'s default, so the lint is switched off
// crate-wide rather than rewriting the decision as `if let`.
#![allow(clippy::single_match)]

use std::{path::Path, process::Command};

/// Extract the asset path from every `include_str!` occurrence on a line.
///
/// Two addressing forms are in use, and both carry the asset path as the last
/// string literal on the line:
///
/// - a literal `include_str!("../../../BuiltinDirective/focus.md")`;
/// - the depth-independent
///   `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/focus.md"))`,
///   which R2 introduced so a relocated module cannot break the address.
///
/// Either way the tarball path is `Source/BuiltinDirective/<name>`, so we split
/// on `BuiltinDirective/` rather than on a particular number of `../`.
fn CollectIncludeStrPaths(Source:&str) -> Vec<String> {
	let mut Out = Vec::new();
	for Line in Source.lines() {
		let Line = Line.trim();
		if !Line.contains("include_str!") {
			continue;
		}
		let mut Rest = Line;
		while let Some(Open) = Rest.find('"') {
			let Inner = &Rest[Open + 1..];
			let Some(Close) = Inner.find('"') else { break };
			let Path = &Inner[..Close];
			if let Some((_, Tail)) = Path.split_once("BuiltinDirective/") {
				Out.push(format!("Source/BuiltinDirective/{Tail}"));
			}
			Rest = &Inner[Close + 1..];
		}
	}
	Out
}

#[test]
fn PackagedTarballContainsAllBuiltinDirectives() {
	let CrateDirectory = env!("CARGO_MANIFEST_DIR");

	// 1. Read Builtin.rs (where the include_str! targets live) and find them.
	let DirectivesPath = Path::new(CrateDirectory).join("Source/Context/Directive/Embedded.rs");
	let Source = std::fs::read_to_string(&DirectivesPath)
		.expect("Source/Context/Directive/Embedded.rs must be readable in the checkout");
	let Targets = CollectIncludeStrPaths(&Source);
	assert!(
		!Targets.is_empty(),
		"expected at least one include_str! target in Source/Context/Directive/Embedded.rs"
	);

	// 2. List the real packaged tarball contents.
	let Output = Command::new("cargo")
		.args(["package", "--list", "--allow-dirty"])
		.current_dir(CrateDirectory)
		.output()
		.expect("failed to spawn `cargo package --list`");
	assert!(
		Output.status.success(),
		"cargo package --list failed: {}",
		String::from_utf8_lossy(&Output.stderr)
	);
	let Listed = String::from_utf8_lossy(&Output.stdout);

	// 3. Every include_str! target must appear in the tarball listing.
	for Target in &Targets {
		assert!(
			Listed.lines().any(|l| l.trim_end() == Target.as_str()),
			"packaged tarball is missing `{}` (referenced by include_str! in Source/BuiltinDirective/).
Fix: ensure it is not excluded by `exclude` in Cargo.toml.",
			Target
		);
	}
}

#[test]
fn PackagedTarballHasLibAndBinTargets() {
	let CrateDirectory = env!("CARGO_MANIFEST_DIR");
	let Output = Command::new("cargo")
		.args(["package", "--list", "--allow-dirty"])
		.current_dir(CrateDirectory)
		.output()
		.expect("failed to spawn `cargo package --list`");
	assert!(Output.status.success());
	let Listed = String::from_utf8_lossy(&Output.stdout);
	assert!(
		Listed.lines().any(|l| l.trim_end() == "Source/Library.rs"),
		"packaged tarball missing Source/Library.rs - no [lib] target would ship"
	);
	assert!(
		Listed.lines().any(|l| l.trim_end() == "Source/Main.rs"),
		"packaged tarball missing Source/Main.rs - no [[bin]] target would ship"
	);
}
