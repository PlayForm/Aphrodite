//! TOML-driven preview template rendering (pre-Rust port).
//!
//! Port of `plugins/aphrodite/_core/template.py::_render_template`: when
//! `[templates.preview.<family>.<ctype>]` format strings are configured they
//! render instead of the hardcoded per-arm preview builders. Resolution per
//! content type: `family[ctype]` → `[templates.reverse][ctype]` mapped key →
//! `family[_default]` → `None` (the caller falls back to the hardcoded
//! builder). `{variable}` substitution mirrors the pre-Rust variable set;
//! unknown variables degrade to empty string - never a panic.
//!
//! Registration mirrors the `Content::State` `Set`
//! pattern: a process-global registry set by `Configuration::Apply::Global::Publish::Fn`
//! (dylib path), `main.rs` (engine binary), and the proxy `/reload` handler
//! (hot-reload).
//!
//! The tree follows the render itself: `State/` is the registry (the singleton,
//! its storage, its accessor), `Set`/`Get` write and read the `[templates]`
//! section, `Family/` does the same for the model-family selector,
//! `Render` is the one public entry point, `Vars/` builds the variable set
//! (one file per variable family), `Extract/` derives the values from content,
//! `Substitute` performs the `{name}` replacement and `Guard` serialises the
//! tests that mutate the registry.
//!
//! Nothing here may gain behaviour: an unconfigured template must leave the
//! caller on the hardcoded builders byte for byte, and a malformed template or
//! an unknown variable must degrade to a shorter string, never to a panic.
//!
//! This facade declares the tree and nothing else. A consumer names the leaf
//! (`Context::Template::Family::Get::Fn`), so the file that defines an item is
//! the only place it is defined and there is exactly one way to spell it.
//!
//! Schema index: the namespace over these 10 child modules; no definition of its own.

pub mod Extract {
	//! The content extractors.
	//!
	//! One leaf per marker the pre-Rust engine recognised: `Exit` (the house `EXIT:<digits>`
	//! trace), `Command` (a `$`/`>` prefixed line), `Commit` (a git hash) and `Diff` (the
	//! `+`/`-` tallies).
	//!
	//! They are heuristics over the FIRST match in the content, and each one answers `None` for
	//! "not found" instead of the pre-Rust placeholder: `"?"`, `""` and `"???????"` are
	//! RENDERINGS of absence, applied once in `Vars::Derive` where the template namespace is
	//! defined. An extractor that spelled the placeholder itself made "no commit in this
	//! content" indistinguishable from a commit whose hash is literally seven question marks.
	//!
	//! Keeping them separate makes it obvious that adding a new marker is a new leaf rather than
	//! another branch in a growing scanner.

	pub mod Command;
	pub mod Commit;
	pub mod Diff;
	pub mod Exit;
}

pub mod Family {
	//! The `[previews] model_family` selector.
	//!
	//! Two leaves, one per direction. The selector is separate from the templates
	//! because it can be set on its own: a configuration may switch family without
	//! redefining any format string, and the two are registered by different keys
	//! in the TOML.

	pub mod Get;
	pub mod Set;
}

pub mod Get;
pub mod Render;
pub mod Set;
pub mod State;
pub mod Substitute;
pub mod Vars;

#[cfg(test)]
pub mod Guard;

#[cfg(test)]
mod Test;
