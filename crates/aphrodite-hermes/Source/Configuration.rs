//! The config-seeded state template, its reload path, and the call-path
//! prediction the dev-only hook log reports.
//!
//! This crate never reads `aphrodite.toml` per call: `Template/` builds the
//! config-seeded `AphroditeState` once per process and every session is a
//! clone of it, `Reload` re-applies a freshly loaded config to a live session
//! through the narrowed core pass (`Apply::Reload::Fn`), which has no directive step at
//! all - the live session owns its directive set, so the authority to overwrite it
//! is absent rather than undone - and `Path/` predicts which compression path a
//! tool call will take from those config fields.
//!
//! Schema index: the namespace over these 4 child modules; no definition of its own.

pub mod Path;
pub mod Reload;
pub mod Template;

#[cfg(test)]
mod Test {
	//! Probes for the config reload path.

	mod Reload;
}
