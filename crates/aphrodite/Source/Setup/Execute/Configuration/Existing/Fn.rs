//! Reading the configuration that is already installed.

use std::path::{Path, PathBuf};

/// `Some(path)` when a configuration is already there.
///
/// An `Option` rather than a `bool` because the caller's next step needs the
/// path, not the answer: a boolean here would have every caller ask
/// `Path::exists` a second time to build the name it already had.
pub(crate) fn Fn(path:&Path) -> Option<PathBuf> {
	path.exists().then(|| path.to_path_buf())
}
