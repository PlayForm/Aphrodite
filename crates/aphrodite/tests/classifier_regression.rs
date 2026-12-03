//! Regression tests for the bench/corpus classifier finding: idiomatic Go
//! source (bench/corpus/code_go.go) was classified as `Build` instead of
//! `source_code` because the case-insensitive `\bERROR\b` log pattern matched
//! the `error` in Go's `(string, error)` return idiom on nearly every
//! function, and log detection runs before code detection.
//!
//! The fix gates the ERROR/WARN log heuristics on log framing (`error[E0308]:`,
//! `warning:`, `[ERROR]`, `ValueError:`) or conventionally UPPERCASE levels,
//! so bare lowercase identifiers never trip log detection.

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

use std::path::PathBuf;

/// Absolute path to the bench corpus fixture, or `None` if this checkout has
/// no bench/corpus (packaged tarball) - tests then fall back to inline
/// content with the same shape, so they never hard-depend on repo layout.
fn CorpusFixture(name:&str) -> Option<String> {
	let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bench/corpus").join(name);
	std::fs::read_to_string(p).ok()
}

fn GoSourceWithErrorReturns() -> String {
	if let Some(Content) = CorpusFixture("code_go.go") {
		return Content;
	}
	// Inline fallback mirroring bench/corpus/code_go.go: many functions with
	// `(string, error)` returns (the old detector classified this as build).
	let mut Content = String::from("package fixture\n\nimport \"fmt\"\n\n");
	for i in 0..8 {
		Content.push_str(&format!(
			"type Record{i} struct {{\n\tID   int64\n\tName string\n\tTags []string\n}}\n\nfunc Process{i}(r \
			 *Record{i}, depth int) (string, error) {{\n\treturn fmt.Sprintf(\"%d-%d\", r.ID, depth+{i}), nil\n}}\n\n"
		));
	}
	Content
}

#[test]
fn GoSourceWithErrorReturnsIsSourceCodeNotBuild() {
	let Content = GoSourceWithErrorReturns();
	let ty = aphrodite::Content::Detect::Type::Fn(&Content);
	assert_eq!(
		ty, "source_code",
		"idiomatic Go with `(string, error)` returns must not be classified as build (found: {ty})"
	);
}

#[test]
fn FramedBuildLogStillDetectsAsBuild() {
	// Rust diagnostics keep their framing - real build logs must still route.
	let Content = "\
   Compiling foo v0.1.0
error[E0308]: mismatched types
  --> src/lib.rs:90:17
warning: unused variable: `pending`
   Compiling bar v0.1.0
error: could not compile `foo`
";
	assert_eq!(aphrodite::Content::Detect::Type::Fn(Content), "build");
}

#[test]
fn BareUppercaseErrorLevelDetectsAsBuild() {
	// Conventionally UPPERCASE log levels still trip log detection.
	let Content = "\
INFO starting build
WARN deprecated API used
ERROR compilation failed
FAILED test_x
PASSED test_y
";
	assert_eq!(aphrodite::Content::Detect::Type::Fn(Content), "build");
}

#[test]
fn BareLowercaseErrorIdentifierIsNotBuild() {
	// A bare lowercase `error` identifier (no framing, no UPPERCASE level)
	// must not classify content as build output.
	let Content = "\
function handle(data) {
    const error = validate(data);
    if (error) {
        return error.message;
    }
    return null;
}
";
	assert_ne!(aphrodite::Content::Detect::Type::Fn(Content), "build");
}

#[test]
fn RealBuildLogFixtureStillDetectsAsBuild() {
	// The corpus control fixture must keep its label after the gating change.
	if let Some(Content) = CorpusFixture("build_log.txt") {
		assert_eq!(aphrodite::Content::Detect::Type::Fn(&Content), "build");
	}
}
