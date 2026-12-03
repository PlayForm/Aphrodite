//! Type resolution: the reported type, its preview source, and its provenance.
//!
//! One entry point (`Classify.rs`) over three leaves that can each answer on their
//! own - `Detect` asks the content detector, `Hinted` recognises the terminal
//! shape, `Refine` upgrades a generic answer. `Source` is the vocabulary they
//! report in, `Hint` the path they were asked for, and `Classified.rs` the value
//! they pass.

pub mod Classified;
pub mod Detect;
pub mod Hint;
pub mod Hinted;
pub mod Refine;
pub mod Source;

use self::{
	Classified::Struct,
	Detect::Fn as Detect,
	Hint::Enum as Hint,
	Hinted::Fn as Hinted,
	Refine::Fn as Refine,
	Source::Enum as Source,
};

/// Resolve the reported `type`, the content the preview is built from, and how
/// the type was decided.
///
/// Shared by the tool-result and terminal-output paths (F14): both resolve an
/// optional classify pair, falling back to Aphrodite's semantic detector with a
/// single terminal override, so the reported `type` AND the preview both carry
/// the high-signal shape.
///
/// The three sources are alternatives in priority order, and each is tried only
/// when the previous one answered nothing - a caller-supplied pair wins
/// outright and is NOT re-detected, because the caller already looked underneath
/// a wrapper this layer cannot see through, and second-guessing it is how the
/// two paths would fork.
///
/// `Hint` names the path: the terminal path allows the shell-shape override,
/// the tool path does not. It is a value rather than a boolean so a call site
/// reads `Hint::Terminal` instead of a `true` whose meaning lives in the callee.
pub(crate) fn Fn<'a>(Content:&'a str, Classify:Option<(&'a str, &'a str)>, Hint:Hint) -> Struct<'a> {
	Classify
		.map(|(ClassifyContent, Type)| {
			Struct { Type:Type.to_string(), Content:ClassifyContent, Source:Source::Supplied }
		})
		.or_else(|| Hinted(Content, Hint))
		.unwrap_or_else(|| Refine(Detect(Content)))
}
