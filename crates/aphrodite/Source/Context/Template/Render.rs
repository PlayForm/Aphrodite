//! The render entry point.

use crate::Context::Template::{State::Fn as State, Substitute::Fn as Substitute, Vars::Fn as BuildVars};

/// Render the configured `[templates.preview]` template for `TypeStr` + `Content`,
/// or `None` when nothing is configured for this type (the caller then runs the
/// hardcoded per-arm builder unchanged).
///
/// Resolution (pre-Rust `_render_template`): the family map is selected by
/// `[previews] model_family` (default `"code_first"` when unset), then
/// `family[ctype]` → `reverse[ctype]` → `family[_default]` → `None`. The chain is
/// `or_else`, so a winner stops the lower candidates instead of every alternative
/// being computed before one is chosen.
///
/// The empty-template check is a separate step from the lookup on purpose: a
/// configured-but-blank format string is a configuration mistake that must fall
/// through to the hardcoded builder, not a template that renders `""`. It is a
/// `let ... else` rather than a test beside the lookup, because "the resolved
/// template is usable" is exactly what the binding means.
///
/// Substitution is defensive: unknown `{variable}`s render as empty strings and a
/// malformed template never panics.
pub fn Fn(TypeStr:&str, Content:&str) -> Option<String> {
	// DEV-ONLY debug instrumentation (crate::Runtime::Debug): template-render counter +
	// verbose line at APHRODITE_DEBUG=2 (captured only when verbose).
	let T0 = (crate::Runtime::Debug::Level::Get::Fn() >= 2).then(std::time::Instant::now);
	let St = State().read().unwrap_or_else(std::sync::PoisonError::into_inner);
	let Templates = St.Templates.as_ref()?;
	let Family = St.Family.clone().unwrap_or_else(|| "code_first".to_string());
	let FamilyTemplates = Templates.Preview.get(&Family)?;
	let Tmpl = FamilyTemplates
		.get(TypeStr)
		.or_else(|| Templates.Reverse.get(TypeStr).and_then(|Mapped| FamilyTemplates.get(Mapped)))
		.or_else(|| FamilyTemplates.get("_default"))?;

	let Tmpl = (!Tmpl.trim().is_empty()).then_some(Tmpl)?;

	let Vars = BuildVars(TypeStr, Content);
	let Out = Substitute(Tmpl, &Vars);

	crate::Runtime::Debug::Count::Bump::Fn(crate::Runtime::Debug::Count::Enum::TemplateRenders);

	// `inspect` runs the verbose line only when the timing gate was taken: a
	// disabled debug level must not pay for a formatted line on every render.
	let _ = T0.inspect(|T0| {
		crate::Runtime::Debug::Log::Verbose::Fn(
			"render_preview",
			&[
				("type", TypeStr.to_string()),
				("bytes", Content.len().to_string()),
				("elapsed_us", T0.elapsed().as_micros().to_string()),
			],
		);
	});

	Some(Out)
}
