//! Rhai scripting engine - user-defined micro-scripts.
//!
//! Port of the pre-Rust `scripting.rs`, feature-gated behind the `scripting`
//! Cargo feature (`pub mod Script` in `Context.rs` is only compiled with the
//! feature on, so the default cdylib build never links rhai).
//!
//! Contract: a script is a `.rhai` file declaring a zero-argument hook
//! function (e.g. `fn on_compress() { ... }`). The engine compiles scripts
//! per call (no AST storage - avoids Send issues), seeds a scope with the
//! hook payload, calls the named function, and chains each script's output
//! into the next script's `Content`. Any script error is warned and skipped
//! (degrade to the previous value) - a failing script must never crash the
//! proxy.
//!
//! The tree is three nouns and their behaviour: `Payload` is what a script
//! sees, this file is one loaded file, and `Engine` is the loader and caller -
//! its 159-line impl split by concern (construction, reload, the mtime check,
//! and one file per hook surface).
//!
//! The rhai `Engine` type is imported as `Rhai` throughout: the module that
//! owns it is now itself named `Engine`, and a bare `Engine::new()` inside
//! `Context::Script::Engine` would read as the module. The alias is the only name
//! change in the port.
//!
//! This file declares the tree and holds the loaded-script type. A consumer
//! names the leaf (`Context::Script::Engine::Struct`), so the file that defines
//! an item is the only place it is defined and there is exactly one way to
//! spell it.
//!
//! One loaded script file.
//!
//! `Struct` is the loaded file and `Declares` is the one question the engine asks of
//! its compiled form. They are apart because the file is storage and the question is the
//! compatibility contract with a user's script.

pub mod Declares;
pub mod Engine;
pub mod Payload;

#[cfg(test)]
mod Test;

use std::{path::PathBuf, time::SystemTime};

/// A single loaded script file.
///
/// The source is kept, not the AST: a Rhai AST is not `Send`, and the engine is
/// held across hook calls on a shared engine instance. Recompiling per call is
/// the price of that, and it is why the mtime is stored - a compile is only paid
/// again when the file changed or a hook actually runs.
pub(crate) struct Struct {
	/// Where the script was loaded from (the identity in every warn line).
	pub(crate) Path:PathBuf,
	/// Last-modified time at load, the reload trigger.
	pub(crate) Mtime:SystemTime,
	/// The script text, compiled per call.
	pub(crate) Source:String,
}
