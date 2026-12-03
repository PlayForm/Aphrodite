//! The compiled-in prompt strings.
//!
//! Every entry here is a FALLBACK, never an override: a `[templates.prompts]`
//! key in aphrodite.toml wins whenever it is present, so editing a string here
//! changes what the model reads only for configurations that leave that key
//! out. The shipped text has to stand on its own for a user who never opens
//! the TOML, and it must never quietly shadow a configured one.
#![allow(non_upper_case_globals)]

use super::Shipped::Const as Shipped;

/// Compiled-in fallback prompt templates - the `[templates.prompts]` keys
/// (pre-Rust port of `_core/template.py` `_render_prompt_tmpl` fallbacks),
/// with the Rust-side current strings where those already ship compiled in
/// (`SessionInject`, `search_hint`). A key absent from the TOML map falls
/// back to its entry here; an unknown key renders as "" (never panics).
pub const Const:&[(&str, &str)] = &[
	("session_inject", Shipped),
	(
		"engine_offload",
		"These messages were offloaded to reduce context. Use aphrodite_retrieve({hash}) if needed. The {tail} \
		 messages below are your active context.",
	),
	(
		"auto_expand_guidance",
		"Tool outputs are auto-expanded - you see full content inline. If you see a CCR marker, retrieve only if the \
		 preview hints at useful content.",
	),
	(
		"catalog_context_warn",
		"context={ctx} msgs - prefer catalog over scanning history",
	),
	("search_hint", "Use aphrodite_retrieve(hash) to expand any entry."),
];
