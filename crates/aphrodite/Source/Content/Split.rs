//! Chain splitting: the scanner that turns one command string into segments.
//!
//! Chain splitting - fine-grained decomposition of chained shell commands.
//!
//! LLMs habitually chain commands (`cd x && cargo build && cargo test`) into
//! one terminal call. The resulting single output blob defeats per-type
//! compression: it is one `Build`-typed entry, retrieved wholesale, and the
//! agent's context pays the full cost whenever it wants any of it.
//!
//! This module rewrites such chains by inserting segment markers between the
//! component commands, and splits the produced output back into per-segment
//! pieces. `pre_tool_call` rewrites the command; `Hook::ToolResult::Entry::Fn`
//! detects the markers and compresses each segment independently, so the
//! agent sees N compact per-segment previews (`[chain:3 | build ... ]`) and
//! retrieves exactly the segment it needs.
//!
//! Safety: markers are plain `echo` statements that never alter command
//! semantics (exit codes, streams, side effects). A chain with zero or one
//! segment, or containing a marker-resisting construct (heredoc, single
//! quotes spanning the separator, trailing backslash continuation), is left
//! untouched.
//!
//! The family is grouped by the two directions of one format: `Split.rs` parses
//! a command into segments, `Marked/` writes the marker rewrite and reads the
//! marked output back apart, `Segment.rs` is the item they pass around and owns
//! the marker's exact bytes (`Segment::Marker`), and `Hint/` is the
//! content-level hint attached to a failed segment.
//!
//! `Prepared/` is the third stage: it owns the batch a split produces, from the
//! parser's owned parts through to the store, so the text a chain was split
//! from is allocated once and each batch is applied at most once.
//!
//! A consumer names the leaf (`Content::Split::Fn`), so the file that defines
//! an item is the only place it is defined and there is exactly one way to
//! spell it.

pub mod Close;
pub mod Quote;

use self::{Close::Fn as CloseSegment, Quote::Enum as Quoting};
use crate::Content::Segment::Struct as Segment;

/// Split a command string into segments on shell separators (`&&`, `;`,
/// newlines), respecting single/double quotes and trailing backslash
/// continuations. Returns `None` for constructs we must not rewrite.
///
/// The scanner matches on `(char, quoting state)` rather than on a character
/// with a guard per arm: the quoting state is the value that decides which
/// characters are significant, so it belongs in the pattern. Two booleans
/// (`in_single`, `in_double`) carry a third state - both set - that the shell
/// cannot reach, and every arm had to re-derive the same fact from them.
pub fn Fn(Command:&str) -> Option<Vec<Segment>> {
	let mut Segments:Vec<Segment> = Vec::new();
	let mut Current = String::new();
	let mut Chars = Command.chars().peekable();
	let mut Quoting = Quoting::None;
	let mut SegIndex = 0usize;

	while let Some(c) = Chars.next() {
		match (c, Quoting) {
			('\'', Quoting::None) => Quoting = Quoting::Single,
			('\'', Quoting::Single) => Quoting = Quoting::None,
			('"', Quoting::None) => Quoting = Quoting::Double,
			('"', Quoting::Double) => Quoting = Quoting::None,
			('\\', _) => {
				// Backslash continuation: swallow the next char (newline or
				// escaped char) so a multi-line command stays one segment.
				Chars.next().into_iter().for_each(|Escaped| {
					Current.push('\\');
					Current.push(Escaped);
				});

				continue;
			},
			('&', Quoting::None) => {
				// `&&` separator; a lone `&` (async) is left alone. The peek is the
				// decision, and its two answers are the two things to do.
				match Chars.next_if(|Next| *Next == '&') {
					Some(_) => SegIndex = CloseSegment(&mut Segments, &mut Current, SegIndex),
					None => Current.push(c),
				}

				continue;
			},
			(';', Quoting::None) | ('\n', Quoting::None) => {
				// A newline between commands is a separator; a trailing
				// backslash already merged the next line into `Current`.
				SegIndex = CloseSegment(&mut Segments, &mut Current, SegIndex);

				continue;
			},
			_ => {},
		}

		Current.push(c);
	}

	let _ = CloseSegment(&mut Segments, &mut Current, SegIndex);

	// Require at least 2 non-empty segments to be worth rewriting, and refuse
	// chains containing a heredoc marker or a `for`/`while` loop spanning
	// segments - rewriting those would corrupt control flow.
	let Segments:Vec<Segment> = Segments.into_iter().filter(|s| !s.Command.trim().is_empty()).collect();
	let Unrewritable = Segments.iter().any(|s| {
		let Lower = s.Command.to_lowercase();

		Lower.contains("<<") || Lower.contains("for ") || Lower.contains("while ")
	});

	(Segments.len() >= 2 && !Unrewritable).then_some(Segments)
}
