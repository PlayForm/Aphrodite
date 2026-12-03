//! Tests for the configuration family, split by what is under test: the env
//! readers (`Environment`), the multi-proxy document (`Parse`), the precedence
//! chain that turns one into a `CLI` (`Resolve`), the loader verbs
//! (`Load`/`Apply`/`Warn`) and the two serializers the process-global areas
//! share.
//!
//! `Guard` and `Shared` are two different serializers and both keep their own
//! name - the collision between the two merged test trees is resolved by what
//! each one guards, not by renaming either one away. `Guard::EnvironmentGuard`
//! pins the `APHRODITE_CACHE_PORT`/`APHRODITE_TOKEN_PORT` env-var cases;
//! `Shared` holds the cwd mutex, the three process-global publication guards
//! and the state-apply wrapper the loader tests need.

mod Apply {
	//! `Apply` tests, split by the section each applier writes.
	//!
	//! The area split is `Load`/`Resolve`/`Apply`/`Warn`; `Apply` is large enough
	//! that it nests once more, one file per applier under test.

	mod Compression;
	mod Directive;
	mod Preview;
	mod Prompt;
	mod Template;
}
mod Environment;
mod Guard;
mod Load;
mod Parse;

mod Resolve {
	//! `Resolve` tests, split by the knob family each one pins down.
	//!
	//! These encode the contract: environment > TOML (proxy over defaults) >
	//! hardcoded default, per knob. They are moved, not rewritten - a weakened
	//! assertion here would hide exactly the drift the chain exists to prevent.
	//!
	//! `Precedence` is the ungated half: the loader's own chain
	//! (runtime override → env → TOML → hardcoded default) over `Document::Struct`,
	//! which is the same chain `aphrodite-hermes` runs without the `proxy` feature.

	mod Default;
	mod Env;
	mod Error;
	mod Mode;
	mod Port;
	mod Precedence;
	mod Timeout;
}

mod Shared;
mod Warn;

use crate::Configuration::Proxy::Multi::Struct as MultiConfiguration;

/// Parse a TOML literal into the multi-proxy model.
///
/// Shared by the parse and resolve areas: every one of those tests is written
/// as "here is the file, what does it resolve to", so the panic-on-invalid
/// wrapper belongs in one place.
pub(super) fn Toml(TomlStr:&str) -> MultiConfiguration { toml::from_str(TomlStr).expect("valid test TOML") }
