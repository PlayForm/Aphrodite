//! The directives baked into the binary.

/// The embedded directive set: identifier and body, in the order they are advertised.
///
/// The identifiers are `BuiltinDirective/<id>.md` file stems and they are data keys, not
/// names: they are surfaced to the model and addressed by
/// `aphrodite_directive("add", ...)`, so they stay lowercase and unchanged while the
/// directory around them is PascalCase.
///
/// The bodies are addressed from the crate root rather than from this file's directory,
/// so relocating this module cannot break the include.
pub(crate) const Const:[(&str, &str); 7] = [
	(
		"focus",
		include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/focus.md")),
	),
	(
		"foresight",
		include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/foresight.md")),
	),
	(
		"ccr-handling",
		include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/ccr-handling.md")),
	),
	(
		"cleanup",
		include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/cleanup.md")),
	),
	(
		"explore",
		include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/explore.md")),
	),
	(
		"lazy",
		include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/lazy.md")),
	),
	(
		"lazy-eval",
		include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/BuiltinDirective/lazy-eval.md")),
	),
];
