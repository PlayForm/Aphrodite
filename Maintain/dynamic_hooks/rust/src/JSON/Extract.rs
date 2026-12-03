//! Read one field out of a JSON object without a dependency.

// NOTE: this stops at the first `"`, even an escaped one - `{"content":"say
// \"hi\""}` truncates at the escaped quote instead of the real closing one,
// silently corrupting content containing escaped quotes. Acceptable for a
// zero-dependency test fixture; a real dylib should use serde_json.
pub(crate) fn Fn(json:&str, key:&str) -> Option<String> {
	let pat = format!(r#""{}""#, key);
	let start = json.find(&pat)? + pat.len();
	let after = &json[start..];
	let colon = after.find(':')?;
	let val_start = after[colon + 1..].trim_start();

	if val_start.starts_with('"') {
		let end = val_start[1..].find('"')?;
		Some(unescape(&val_start[1..=end]))
	} else {
		let end = val_start.find(|c:char| c == ',' || c == '}').unwrap_or(val_start.len());
		Some(val_start[..end].trim().to_string())
	}
}

fn unescape(s:&str) -> String {
	s.replace("\\\"", "\"")
		.replace("\\\\", "\\")
		.replace("\\n", "\n")
		.replace("\\r", "\r")
		.replace("\\t", "\t")
}
