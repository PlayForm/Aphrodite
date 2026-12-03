//! The scripting engine.
//!
//! This file is the type and its constructor, then one leaf per concern:
//! `Reload` rescans the script dirs, `Check` is the mtime trigger, `Run`
//! is the hook call itself, and `Compress`, `Marker`, `Retrieve` are the
//! three pre-Rust compatibility surfaces over it. Each leaf is named for the
//! method it defines, so `Engine::Compress` is the `Compress` surface and
//! there is one way to spell it.
//!
//! The `.rhai` hook function each surface drives is a separate, script-facing
//! contract - `on_compress`, `on_marker`, `on_retrieve` - and is passed as a
//! string at the call site. Renaming a method here does not rename a hook.
//!
//! Every leaf is an `impl` block on the same type. They are split by concern
//! rather than by visibility so the 159-line impl never hides a whole behaviour
//! behind a scroll - the reload path and the call path are different failure
//! modes and are read for different reasons.
//!
//! The engine type and its constructor.

pub mod Check;
pub mod Compress;
pub mod Marker;
pub mod Reload;
pub mod Retrieve;
pub mod Run;

use std::{path::PathBuf, sync::Mutex};

use super::Struct as Script;

/// Rhai micro-script engine: loads `.rhai` files from the script dirs,
/// evaluates their hook functions against a hook payload, and degrades
/// (warn + pass-through) on any script error - never panics.
///
/// The script list sits behind a mutex because `Run` takes `&self` and the
/// reload path rewrites the list from another call site; the dirs are fixed at
/// construction. Both fields are crate-visible so the reload, check and test
/// leaves can operate on the same engine without a second copy of the list.
pub struct Struct {
	/// The loaded scripts, replaced wholesale by `Reload`.
	pub(crate) Scripts:Mutex<Vec<Script>>,
	/// Directories scanned by `Reload`, in precedence order.
	pub(crate) Directories:Vec<PathBuf>,
}

impl Struct {
	/// Create the engine and load every `.rhai` file from the default script
	/// dirs (`~/.hermes/aphrodite/scripts` and `scripts/aphrodite` relative to
	/// the cwd). Missing dirs are skipped silently.
	///
	/// The home dir is the platform user home rather than `Runtime::Home::Runtime::Fn`:
	/// this is a pre-Rust compatibility surface whose directory is part of the
	/// documented layout, and moving it would orphan every script a user has
	/// already installed.
	pub fn new() -> Self {
		let Home = dirs::home_dir().unwrap_or_default();
		let Built = Struct {
			Scripts:Mutex::new(Vec::new()),
			Directories:vec![
				Home.join(".hermes").join("aphrodite").join("scripts"),
				PathBuf::from("scripts/aphrodite"),
			],
		};
		Built.Reload();
		Built
	}
}

impl Default for Struct {
	/// `Default` is the same as [`Struct::new`]: an engine with the default
	/// script dirs and every loadable script already read. It exists because
	/// clippy requires it beside a zero-argument `new`, and it must not mean
	/// "empty engine" - a caller reaching for `Default` wants the loaded one.
	fn default() -> Self { Self::new() }
}
