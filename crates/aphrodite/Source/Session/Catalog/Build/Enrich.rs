//! The TOC-only fields.

use crate::{
	Session::Catalog::{Build::Recommendation, Mode},
	Session::State::Struct as AphroditeState,
};

/// Add the fields only a TOC catalog carries.
///
/// One decision: a `Full` catalog gets nothing, a `TOC` catalog gets its
/// recommendations and the configured `search_hint`. `for_each` over the `Option` is the
/// shape because the enrichment is a side effect on a value that may not exist - the list
/// answers `None` when there is nothing to suggest, and a `None` must leave the JSON
/// untouched rather than add an empty field.
///
/// The hint comes from `[templates.prompts] search_hint` (pre-Rust port) and falls back
/// to the compiled-in string when the key is absent, which `RenderPrompt` already
/// decides.
pub(crate) fn Fn(State:&AphroditeState, Mode:&Mode::Enum, Result:&mut serde_json::Value) {
	let Recommendations = match Mode {
		Mode::Enum::Full => None,
		Mode::Enum::TOC => Recommendation::Fn(State),
	};

	Recommendations.into_iter().for_each(|Recommendations| {
		Result["recommendations"] = serde_json::json!(Recommendations);
		Result["hint"] = serde_json::json!(crate::Context::Flow::Prompt::Render::Fn(State, "search_hint", &[]));
	});
}
