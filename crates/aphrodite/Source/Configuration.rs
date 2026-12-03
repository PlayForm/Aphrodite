//! Configuration: one parsed `aphrodite.toml` document, the verbs that find,
//! resolve and apply it, and the two typed surfaces the binary runs on.
//!
//! The family is split by verb, because the verbs fail differently:
//! `Load` finds and parses a file (a broken file degrades to defaults),
//! `Resolve` reads one knob (an unusable value falls through to the default),
//! and `Apply` writes a whole section into `AphroditeState` (nothing fails;
//! missing directories substitute builtins). `Document` is the inert model all
//! three operate on, `Default` is the "nothing is configured" value, and
//! `Warn` is the single diagnostic that must survive a host process with no
//! tracing subscriber.
//!
//! Two typed surfaces live here and must stay distinguishable: the **command
//! line** (`CLI`) and the **file** (`Proxy`). They meet at exactly one place -
//! `Proxy::Multi::Resolve::Resolve`, which produces the CLI-shaped value
//! from the TOML document - so a knob that exists in both has one documented
//! precedence (env > TOML > default) instead of two.
//!
//! `Environment` holds the two env readers every resolution chain shares.
//!
//! # Feature gates
//!
//! This context root is **not** gated. `aphrodite-hermes` depends on
//! `Document`, `Default`, `Load`, `Resolve`, `Apply` and `Warn`, and builds
//! with `default-features = false`; gating the root would break that leg.
//! Only the two surfaces that need `clap` carry a gate, one `mod` line each:
//!
//! - `#[cfg(feature = "proxy")] pub mod CLI;`
//! - `#[cfg(feature = "proxy")] pub mod Proxy;`
//! - `#[cfg(all(test, feature = "proxy"))] pub mod Test;`
//!
//! Everything else compiles without the `proxy` feature. The one
//! proxy-dependent item inside the ungated tree keeps its own narrow gate
//! (`Apply::Global::Rendering`'s `From<&Multi>` impl and the `Multi` import
//! beside it), because lifting that gate to the parent would drag `Proxy` -
//! and `clap` - into the `--no-default-features` build.
//!
//! This file declares only. A caller names the leaf
//! (`Configuration::Proxy::Mode::Enum`), so the file that defines an item is
//! the only place it is defined.
//!
//! Schema index: the namespace over these 10 child modules; no definition of its own.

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

pub mod Document;

pub mod Environment {
	//! Environment-variable readers shared by the whole crate.

	pub mod Bool;
	pub mod Text;
	pub mod Warn;
}

pub mod Load {
	//! Producing a `Document::Struct`: where the file is searched for, how an
	//! explicit path is read, how a reload replaces one, and how a runtime
	//! override is set.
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

pub mod Warn;

#[cfg(feature = "proxy")]
pub mod CLI;

#[cfg(feature = "proxy")]
pub mod Proxy;

#[cfg(all(test, feature = "proxy"))]
pub mod Test;
