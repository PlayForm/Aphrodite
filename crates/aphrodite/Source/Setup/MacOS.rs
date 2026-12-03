//! Gatekeeper-safe artifact install for macOS.
//!
//! Every file setup puts on a macOS install path - the binary and both dylibs -
//! goes through this module, because the treatment is not optional: `fs::copy`
//! preserves the quarantine attribute and the stale install name, and Gatekeeper
//! kills the process that loads the result. It is not a general copy helper and
//! it is not called on any other platform; the non-macOS paths copy and chmod
//! directly.
//!
//! Each step answers an `Outcome`: `Done`, or `Warned` carrying the line to
//! print. `Fn` runs the steps, collects the outcomes in the order they ran, and
//! hands the warnings to one sink - so a step cannot fail silently, and no step
//! decides for itself whether anyone hears about it.
//!
//! Copy `Src` to `Dest` with the full macOS treatment, then harden permissions.
//!
//! `DylibIDName` is `Some(name)` for a dylib copy - the install name is rewritten
//! to `@rpath/<name>` and the artifact is ad-hoc re-signed - and `None` for a
//! plain binary copy, which has no dylib ID to rewrite and no
//! signature-invalidating relink.
//!
//! It is not best-effort. A non-zero exit from `ditto` counts as failure and
//! takes the fallback, and every tool that is missing or fails warns with the
//! consequence named, because a swallowed `let _ =` here is what made the SIGKILL
//! bug look intermittent on source builds. Getting this wrong leaves an artifact
//! at the install path that macOS refuses to load, and the only symptom is a
//! plugin that never starts.
//!
//! Each tool's outcome is folded into the one fact the code branches on - did it
//! succeed - with `is_ok_and`, so a spawn failure and a non-zero exit are the same
//! answer and neither needs its own arm.
//!
//! Every path is passed as an `OsStr` argument. The old calls went through
//! `Dest.to_str().unwrap_or("")`, which on a path that is not valid UTF-8 handed
//! the tools an empty string: `ditto` copied nothing, `xattr` cleaned nothing, and
//! `install_name_tool`/`codesign` silently "succeeded" against no file.

pub mod Copy;
pub mod Dylib;
pub mod Fallback;
pub mod Outcome;

use std::{fs, path::Path};

use crate::{
	Runtime::Logging::Stderr::Fn as StderrLine,
	Setup::Write::Permissions::Fn as SecurePerms,
};

/// Copy `Src` to `Dest` with the full macOS treatment, then harden permissions.
pub fn Fn(Src:&Path, Dest:&Path, DylibIDName:Option<&str>, Mode:u32) -> anyhow::Result<()> {
	let _ = fs::remove_file(Dest);

	let Copied = Copy::Fn(Src, Dest)?;
	let Treated = DylibIDName.map_or_else(Vec::new, |Name| Dylib::Fn(Dest, Name));

	std::iter::once(Copied)
		.chain(Treated)
		.filter_map(Outcome::Warning::Fn)
		.for_each(|Warning| StderrLine(&Warning));

	SecurePerms(Dest, Mode)?;

	Ok(())
}
