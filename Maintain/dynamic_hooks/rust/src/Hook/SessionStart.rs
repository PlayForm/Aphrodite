//! `session_start` - the load acknowledgement.

pub(crate) fn Fn(_args:&str) -> String {
	format!(
		r#"{{"status":"ok","msg":"💋 aphrodite v{} - dylib loaded"}}"#,
		env!("CARGO_PKG_VERSION")
	)
}
