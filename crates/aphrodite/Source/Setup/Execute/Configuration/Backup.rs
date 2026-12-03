//! Copying the configuration aside before it is rewritten.

use std::{
	fs,
	path::{Path, PathBuf},
	time::{SystemTime, UNIX_EPOCH},
};

use anyhow::Context;

/// Copy `Existing` beside itself under a timestamped name and return the copy.
///
/// `--force` rewrites the configuration from the shipped template, which
/// discards every tuned value in the file. The old copy is the operator's, and
/// a backup is cheaper than asking them to remember what they had set.
///
/// The stamp is seconds since the epoch: two forced runs inside one second
/// overwrite the same backup, which is the right answer - the second run's
/// "before" is the first run's template, and keeping a chain of identical
/// templates helps nobody.
pub(crate) fn Fn(Existing:&Path, Directory:&Path) -> anyhow::Result<PathBuf> {
	let Stamp = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map_or(0, |Elapsed| Elapsed.as_secs());
	let Backup = Directory.join(format!("aphrodite.toml.bak-{Stamp}"));

	fs::copy(Existing, &Backup).with_context(|| format!("back up {} to {}", Existing.display(), Backup.display()))?;

	println!("backing up config -> {}", Backup.display());

	Ok(Backup)
}
