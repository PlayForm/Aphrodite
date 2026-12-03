//! Line-window pagination of a resolved payload.
//!
//! One request, four questions, one leaf each: `Mode/` is what was asked for
//! (`Exact` or a `Window`), `Slice` cuts the document, `Outcome` is what
//! cutting produced, and `Render/` turns that outcome into the wire body and the
//! truncation flag. `Fn` is the compatibility adapter for the old
//! `(offset, limit)` pair and holds no arithmetic of its own.
//!
//! The split exists because the two requests are two contracts: `Exact` must
//! return the original bytes so the body hashes to its own marker hash, while a
//! `Window` must return an annotated range. `Limit == 0` used to mean both.
//!
//! The `(offset, limit)` compatibility entry point.

pub mod Mode;
pub mod Outcome;
pub mod Render {
	//! Rendering a slicing outcome.
	pub mod Text;
	pub mod Truncated;
}
pub mod Slice;

/// Slice `Content` to the requested line window, as the wire pair spells it.
///
/// This is the whole of the compatibility surface for the old signature: it
/// parses the pair into a [`Mode::Enum`], slices, and renders. Every decision
/// lives in those leaves, so there is no second copy of the window arithmetic
/// here and a caller that wants the typed form can take
/// `Page::Mode::Parse::Fn` + `Page::Slice::Fn` directly (the handler
/// does exactly that, because it needs the mode again for the live-container
/// progression).
///
/// `limit: 0` keeps its meaning through
/// [`Mode::Parse::Fn`]: no offset and no limit is the exact,
/// content-addressed document; a non-zero offset with no limit is the tail of the
/// document, annotated and truncated, exactly as before.
pub fn Fn(Content:&str, Offset:usize, Limit:usize) -> anyhow::Result<(String, bool)> {
	let Mode = Mode::Parse::Fn(Offset, Limit);
	let Outcome:Outcome::Enum = Slice::Fn(Content, &Mode)?;

	Ok((Render::Text::Fn(Content, &Outcome), Render::Truncated::Fn(&Outcome)))
}

