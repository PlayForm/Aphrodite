//! Recording the plugin directory as setup's own install.

use std::fs;

use anyhow::Context;

use crate::Setup::{
	Run::Context::Struct as SetupContext,
	Write::{Marker, Permissions::Fn as SecurePerms},
};

/// Write the marker into the plugin directory.
///
/// Written by the loader step, because that is the step that takes the
/// directory: a run that writes `__init__.py` owns the directory, and the marker
/// is how the next run knows it. The body names the version that wrote it, so a
/// stale marker in a directory nobody upgraded is visible rather than silent.
pub(crate) fn Fn(Context:&SetupContext) -> anyhow::Result<()> {
	let path = Context.PluginDirectory.join(Marker::Const::Const);
	let Body = format!("aphrodite setup v{}\n", env!("CARGO_PKG_VERSION"));

	fs::write(&path, Body).with_context(|| format!("write the setup marker {}", path.display()))?;

	SecurePerms(&path, 0o644)?;

	Ok(())
}
