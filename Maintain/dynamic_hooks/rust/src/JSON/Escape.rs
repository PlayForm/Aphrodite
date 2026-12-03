//! Render a `&str` into a JSON string body without a dependency.

pub(crate) fn Fn(s:&str) -> String {
	s.replace('\\', "\\\\")
		.replace('"', "\\\"")
		.replace('\n', "\\n")
		.replace('\r', "\\r")
		.replace('\t', "\\t")
}
