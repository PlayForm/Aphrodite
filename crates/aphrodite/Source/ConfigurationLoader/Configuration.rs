//! The configuration model - one parsed `aphrodite.toml` plus the runtime
//! overrides that outrank it.
//!
//! `Struct` is inert: it holds the table and answers questions about it. It
//! does not know how the file was found (`Load`), how a single knob is
//! resolved (`Resolve`), or how a section reaches runtime state (`Apply`).
//! Keeping those three verbs in separate subtrees is what stops a resolution
//! chain from growing a second, subtly different copy in an applier.

	pub mod Apply {
		//! Writing resolved configuration into runtime state.
		//!
		//! Two passes, one per lifecycle: `Startup` applies every section to a fresh
		//! session, `Reload` applies every section a live session has not taken ownership of
		//! (all of them but `[directives]`). The distinction is the authority each pass
		//! holds, and it is expressed by the applier list it runs rather than by a flag.
		//!
		//! `Section` holds one applier per configuration section, and `Startup`/`Reload` hold
		//! the ordered lists. The split exists so a section can be read, changed and tested
		//! without touching the other seven - it is not licence to reorder them, because a few
		//! sections seed values the next one reads (`ChainSplit::Floor` from
		//! `ChainSplit::Minimum`, `Directive::Active` from the loaded set).
		//!
		//! `Global` is separate because those appliers do not write state at all - they
		//! write process globals that paths without an `AphroditeState` (hooks, the dylib,
		//! the poll worker) read.

		pub mod Global;
		pub mod Reload;

		pub mod Section {
			//! One applier per configuration section.
			//!
			//! `[compression]` is the exception to "one file per section": it carries
			//! enough knobs that a single applier would be several screens long, so it is
			//! split by concern into `Engine` (thresholds and upstream defaults),
			//! `Runtime` (toggles and caps), `Debug` and `ChainSplit`.

			pub mod ChainSplit;
			pub mod Debug;
			pub mod Directive;
			pub mod Engine;
			pub mod Flow;
			pub mod Prompt;
			pub mod Probe;
			pub mod Runtime;
			pub mod Template;
		}
		pub mod Startup;
	}

pub mod Default;

pub mod Load {
	//! Producing a `Struct`: where the file is searched for, how an explicit path
	//! is read, how a reload replaces one, and how a runtime override is set.
	//!
	//! One file per concern. Every path through this subtree degrades to defaults
	//! on failure - a broken `aphrodite.toml` must never stop the engine from
	//! starting, only make it louder.

	pub mod File;
	pub mod Override;
	pub mod Reload;
	pub mod Search;
}

pub mod Resolve {
	//! Resolving one knob through the precedence chain: runtime override → env
	//! var → TOML key → hardcoded default.
	//!
	//! One file per knob family. The chains are the contract of this module and
	//! are deliberately NOT factored into a shared helper: each family has a
	//! different answer for "the value is present but unusable", and collapsing
	//! them into one generic resolver is how those differences get lost.

	pub mod Bool;
	pub mod Limit;
	pub mod List;
	pub mod Number;
	pub mod Section;
	pub mod Size;
	pub mod Template;
	pub mod Text;
}

use std::collections::HashMap;

/// Configuration value resolution: env var → TOML → default.
///
/// One `Struct` per loaded file. `raw` is the parsed TOML table, `Overrides`
/// is the runtime map that outranks both the environment and the file, and
/// `ParseFailure` records why a found-but-broken file was abandoned.
///
/// A `Struct` is never an error value: a missing file, an unreadable file and
/// a syntactically broken file all produce a usable `Struct` holding defaults.
/// The only difference a caller can observe is `ParseFailure` (and the
/// warning `Warn::Fn` emits), which is exactly what keeps "defaults in effect
/// because nothing is configured" distinguishable from "defaults in effect
/// because the file is broken".
pub struct Struct {
	/// The parsed TOML table. Empty when no file was found or the file failed
	/// to parse - an empty table resolves every knob to its default.
	pub(crate) raw:toml::Table,
	/// Runtime overrides set through `Load::Override::Set`, keyed by env-var name.
	/// They outrank both the environment and the TOML file, which is what
	/// makes them usable as a test and operator escape hatch.
	pub(crate) Overrides:HashMap<String, String>,
	/// Set when a found `aphrodite.toml` failed to parse and the loader
	/// fell back to defaults - carried into `AphroditeState::config_error`
	/// so `AphroditeStats` can surface "defaults in effect (parse failed)"
	/// and the failure is never indistinguishable from "config not set".
	pub ParseFailure:Option<String>,
}
