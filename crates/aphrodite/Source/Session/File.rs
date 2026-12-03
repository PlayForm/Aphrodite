//! The referenced-files list.
//!
//! The list is what lets the turn context say "you already have this file" -
//! so it must reflect the most recent touch of each path, not the first. A
//! path is therefore removed and re-pushed on every reference, and the oldest
//! distinct path is evicted when the list is full.
//!
//! - `Struct` - the list, the tool set and the delta counter.
//! - `Default.rs` - the seed: the default file-tool set, an empty list.
//! - `Record.rs` - record one reference, newest at the front.
//! - `Cap.rs` - the list's cap.
//!
//! The referenced-files domain's own fields.
//!
//! Split out of `State::Struct` so the file-tracking hooks take
//! `&mut File::Struct`: recording a reference needs the recency list, and the
//! observation hook needs the tool set that decides what counts as a file
//! touch. Neither needs the store, the markers or the configuration.

pub mod Cap;
pub mod Default;
pub mod Record;

use std::collections::VecDeque;

/// The referenced-files list, the tool set that feeds it, and the delta counter
/// the catalog renderer uses to avoid re-listing the same paths.
#[derive(Clone)]
pub struct Struct {
	/// Referenced files: {filepath: last_tool_name}
	pub Recent:VecDeque<(String, String)>,
	/// File tools set.
	pub Tools:Vec<String>,
	/// Number of referenced files the last time catalog_summary rendered,
	/// for delta-only file listing (04-F4: stops re-listing same 5 files).
	pub Emitted:usize,
}
