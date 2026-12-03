//! The CCR-type → reducer registry.
//!
//! The registry is where several CCR type strings are allowed to share one
//! reducer (every `code_*` family is the same signature scan). It is rebuilt
//! per call on purpose: the map is small, immutable in practice, and a
//! process-global `LazyLock` would have to be reasoned about across the dylib
//! hot-reload path, where statics outlive the code that built them.
//!
//! A type that is absent from the registry is the "no reducer" answer - that
//! is what makes stage-2 a no-op for previews, listings and everything else
//! whose bytes are already dense.

use std::collections::HashMap;

use crate::Content::{
	Reduce::{Build, Code, Diff, JSON},
	Reducer::Type,
};

/// Registry mapping CCR types to their reducer functions.
pub fn Fn() -> HashMap<&'static str, Type> {
	let mut m:HashMap<&'static str, Type> = HashMap::new();
	m.insert("json", JSON::Fn);
	m.insert("json_list", JSON::Fn);
	m.insert("json_array", JSON::Fn);
	m.insert("diff", Diff::Fn);
	m.insert("git", Diff::Fn);
	m.insert("build_output", Build::Fn);
	m.insert("build_error", Build::Fn);
	m.insert("build", Build::Fn);
	m.insert("log", Build::Fn);
	m.insert("code_rust", Code::Fn);
	m.insert("code_python", Code::Fn);
	m.insert("code_go", Code::Fn);
	m.insert("code_js", Code::Fn);
	m.insert("code_ts", Code::Fn);
	m.insert("code_sh", Code::Fn);
	m.insert("code", Code::Fn);
	m.insert("source_code", Code::Fn);
	m
}
