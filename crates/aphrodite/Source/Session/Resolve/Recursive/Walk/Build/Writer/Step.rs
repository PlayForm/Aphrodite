//! One occurrence appended to the output.

use crate::Session::Resolve::{
	Halt,
	Nested,
	Parse::Occurrence::Struct as Occurrence,
	Traversal::Struct as Traversal,
};

/// Append the gap before this occurrence and the text that replaces it.
///
/// The budget is charged BEFORE the append, so a bounded expansion stops as soon
/// as the next segment cannot fit instead of building the document and measuring
/// it afterwards. An abandoned nested expansion stops the whole walk: inlining a
/// document that still carries a marker is what the budget exists to prevent.
pub(crate) fn Fn(
	Writer:super::Struct,
	(Occurrence, Resolved):(&Occurrence<'_>, &Nested::Enum),
	Content:&str,
	Traversal:&mut Traversal,
) -> Result<super::Struct, Halt::Enum> {
	let Gap = &Content[Writer.Cursor..Occurrence.Span.start];
	let Filled = match Resolved {
		Nested::Enum::Replaced(Text) => Text.as_str(),
		Nested::Enum::Unresolved => Occurrence.Marker,
		Nested::Enum::Abandoned => return Err(Halt::Enum::Budget),
	};

	Traversal
		.Charge(Writer.Out.len() + Gap.len() + Filled.len())
		.ok_or(Halt::Enum::Budget)?;

	let mut Out = Writer.Out;
	Out.push_str(Gap);
	Out.push_str(Filled);

	Ok(super::Struct { Out, Cursor:Occurrence.Span.end })
}
