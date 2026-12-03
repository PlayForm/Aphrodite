//! CLI configuration for aphrodite.
//!
//! Generic LLM proxy - works with any OpenAI-compatible API.
//! Cache and Token modes with CCR, tool relay, programmatic CCR.
//!
//! Two surfaces live here and must stay distinguishable: the **command line**
//! (`CLI`) and the **file** (`Proxy`). They meet at exactly one place -
//! `Proxy::Multi::Resolve::Resolve`, which produces the CLI-shaped value
//! from the TOML document - so a knob that exists in both has one documented
//! precedence (env > TOML > default) instead of two.
//!
//! `Environment` holds the two env readers every resolution chain shares.
//!
//! This file declares only. A caller names the leaf
//! (`Configuration::Proxy::Mode::Enum`), so the file that defines an
//! item is the only place it is defined.

pub mod CLI;

pub mod Environment {
	//! Environment-variable readers shared by the whole crate.

	pub mod Bool;
	pub mod Text;
	pub mod Warn;
}

pub mod Proxy {
	//! `aphrodite.toml` - the multi-proxy configuration model.
	//!
	//! Every struct here mirrors one TOML table, and the field names ARE the wire
	//! format: they are what an operator writes in `aphrodite.toml` and what
	//! `serde` deserialises. They stay `snake_case` for that reason alone.
	//!
	//! All knobs are `Option`, because "absent" is a distinct state from "zero"
	//! or "false" - the resolver in `MultiConfig::resolve` only overrides what was
	//! actually written.

	pub mod Compression;
	pub mod Defaults;
	pub mod Mode;
	pub mod Multi;
	pub mod Previews;
	pub mod Prompts;
	// `Proxy` inside `Proxy` is the table's own name: `[[proxies]]` entries are
	// the domain, and the directory has to carry it. Renaming the leaf would
	// hide that the struct is the entry itself.
	#[allow(clippy::module_inception)]
	pub mod Proxy;
}

#[cfg(test)]
pub mod Test;
