//! TOML config loader - port of `plugins/aphrodite/_core/config.py`.
//!
//! Priority: env var > `aphrodite.toml` > hardcoded default, resolved per
//! knob. Search paths: cwd, then `~/.hermes/aphrodite/` - the config is NEVER
//! resolved relative to the binary (or the plugin dir).
//!
//! The tree is split by verb, because those verbs fail differently:
//! `Configuration::Load` finds and parses a file (a broken file degrades to
//! defaults), `Configuration::Resolve` reads one knob (an unusable value falls
//! through to the default), and `Configuration::Apply` writes a whole section
//! into `AphroditeState` (nothing fails; missing directories substitute
//! builtins). `Warn` holds the single diagnostic that must survive a host
//! process with no tracing subscriber.
//!
//! This file declares and re-exports only.

pub mod Configuration;
pub mod Warn;

#[cfg(test)]
mod Test {
	//! Tests for the configuration loader, split by the verb under test: `Load`
	//! (file resolution), `Resolve` (precedence), `Apply` (section → state) and
	//! `Warn` (the parse-failure diagnostic).
	//!
	//! `Guard` holds the two process-global serializers the areas share - cwd and
	//! env are process state, so the tests that touch them cannot run in
	//! parallel with each other.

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
	mod Guard;
	mod Load;
	mod Resolve;
	mod Warn;
}
