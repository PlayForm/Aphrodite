//! The metadata block that accompanies a compressed marker.
//!
//! Built per content family: the facts worth reporting about a build log are
//! not the facts worth reporting about a JSON payload. It is the model's map of
//! what it is no longer holding, so a misleading block is a bug. `Fn` is the
//! dispatcher, each family is its own file, and `Field` is the typed value every
//! producer returns instead of appending formatted strings to a caller's vector.
//!
//! Every producer returns typed fields in the order the model should read them;
//! the family is a `ContentType::Family` value, not a string comparison, so the
//! threshold scaler and this renderer cannot disagree about what a name means.

pub mod Build;
pub mod Code;
pub mod Diff;
pub mod Error;
pub mod Field;
pub mod Git;
pub mod Go;
pub mod JS;
pub mod JSON;
pub mod Linter;
pub mod Log;
pub mod Python;
pub mod Rust;
pub mod Text;

use crate::Transport::Analysis::Struct as ContentAnalysis;
use crate::Transport::ContentType::Family::{
	Classify::Fn as ClassifyFamily,
	Enum as ContentFamily,
};
use crate::Transport::Metadata::Field::Struct as MetadataField;

/// The marker's metadata block: `;`-separated `key=value`, at most 400 chars.
pub(crate) fn Fn(Analysis:&ContentAnalysis<'_>) -> String {
	let Parts:Vec<MetadataField> = match ClassifyFamily(Analysis.Ct()) {
		ContentFamily::CodeRust => Rust::Fn(Analysis),
		ContentFamily::CodePython => Python::Fn(Analysis),
		ContentFamily::CodeGo => Go::Fn(Analysis),
		ContentFamily::CodeJS => JS::Fn(Analysis),
		ContentFamily::Code => Code::Fn(Analysis),
		ContentFamily::Error => Error::Fn(Analysis),
		ContentFamily::Diff => Diff::Fn(Analysis),
		ContentFamily::Git => Git::Fn(Analysis),
		ContentFamily::BuildOutput => Build::Fn(Analysis),
		ContentFamily::Log => Log::Fn(Analysis),
		ContentFamily::Linter => Linter::Fn(Analysis),
		ContentFamily::Json | ContentFamily::ToolOutput => JSON::Fn(Analysis),
		ContentFamily::Text | ContentFamily::Other => Text::Fn(Analysis),
	};

	// `;` separates fields and is safe inside the marker's `|` delimiters;
	// commas separate list items within a value. 400 chars is coding-tuned:
	// enough for ~25 function names.
	let Joined = Parts.iter().map(MetadataField::Render).collect::<Vec<_>>().join(";");
	let Truncated:String = Joined.replace('\n', " ").replace('\r', "").chars().take(400).collect();

	Truncated.trim_end_matches([';', ' ', ',']).to_string()
}
