//! CCR marker generation - 1:1 port of plugins/aphrodite/_marker/marker.py
//!
//! Generates <<<CCR:hash|type|size>>> markers with TOML-driven templates.
//!
//! The marker line is a wire format: the LLM reads it and the resolver parses
//! it, so the grammar (`<<<CCR:{hash}|{type}|{size}>>>`) and the preview line
//! under it are a contract, not a rendering choice. Anything that changes a
//! byte of that output changes what every already-emitted marker means.
//!
//! The tree separates the two halves - producing a marker and reading one back
//! - because they fail in opposite directions:
//!
//! - `Format/` - rendering: the entry point, the template dispatch, the fixed
//!   fallback grammar, the "already bracketed?" test, `{var}` substitution, and
//!   the process-global template registration.
//! - `Parse/` - reading: hash normalization, hash validity, preview extraction,
//!   and the multi-family hash extractor.
//! - `Test/` - the battery, split by area.
//!
//! This facade re-exports the exact public names the rest of the crate (and
//! `aphrodite-hermes` via `Library.rs`) depends on.
//!
//! Schema index: the namespace over these 3 child modules; no definition of its own.

pub mod Format;

pub mod Parse {
	//! Reading markers back - the parse half of the wire format.
	//!
	//! Four independent questions, one file each, because they are asked at
	//! different boundaries: a hash handed to a retrieve entry point is normalized
	//! before anything else looks at it, validity is a gate, the preview is a
	//! display concern, and extraction scans arbitrary text that may contain zero,
	//! one or many markers in three different delimiter families.

	pub mod Extract;
	pub mod Normalize;
	pub mod Preview;
	pub mod Valid;
}

#[cfg(test)]
pub mod Test {
	//! Test battery for the marker module, split by area.
	//!
	//! `Parse.rs` pins the reading half (normalization, validity, extraction
	//! families, preview parsing); `Format.rs` pins the rendering half and the
	//! doubling-bug regression; `Template.rs` pins the TOML-driven block templates
	//! and `{var}` substitution.

	mod Format;
	mod Parse;
	mod Template;
}
