//! The classifier - your compression logic lives here.
//!
//! One function renders the preview line the transforms answer with:
//! `[error:NL NB] first-line`, `[warn:...]` or `[ok:...]`.

pub(crate) fn Fn(content:&str) -> String {
	let lines = content.lines().count();
	let chars = content.len();
	let first_line = content.lines().next().unwrap_or("").chars().take(60).collect::<String>();

	if content.contains("error") || content.contains("Error") {
		format!("[error:{}L {}B] {}", lines, chars, first_line)
	} else if content.contains("warning") {
		format!("[warn:{}L {}B] {}", lines, chars, first_line)
	} else {
		format!("[ok:{}L {}B] {}", lines, chars, first_line)
	}
}
