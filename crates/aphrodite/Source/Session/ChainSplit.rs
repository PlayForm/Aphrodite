//! The Tier 1 teaching loop - consequence-driven chain-split thresholds.
//!
//! Chain splitting turns one giant tool output into N segment markers. Whether
//! that helps is not knowable up front: it depends on whether the agent
//! actually retrieves the segments. This module records what was produced,
//! attributes each later resolve back to the event that produced it, and moves
//! the minimum-segment threshold within its bounds from the retrieval ratio.
//!
//! The threshold is machinery. Nothing here is rendered to the LLM: no
//! directive text changes, no summary changes, no marker changes. The agent
//! learns from the consequence (a marker it did or did not need), never from
//! an instruction.
//!
//! - `Struct` - the switch, the three bounds, the ledger and the map.
//! - `Default.rs` - the seed: off, floor 2, ceiling 6, empty ledger.
//! - `Entry.rs` - one event's consequence record (the item).
//! - `Record.rs` - record a split and register its segment hashes.
//! - `Retrieve.rs` - attribute a resolve to its event, once.
//! - `Adapt.rs` - the ratio rule and its bounds.
//! - `Cap.rs` - the ledger's ring cap.
//! - `Window/Minimum.rs` - how much evidence the adaptation requires.
//!
//! The chain-split domain's own fields.
//!
//! Split out of `State::Struct` so the teaching loop takes
//! `&mut ChainSplit::Struct`: recording a split, attributing a resolve and
//! adapting the threshold need the switch, the three segment-count bounds, the
//! consequence ledger and the attribution map. The turn number a split is
//! stamped with is passed in, because the loop has no other business with the
//! session's turn bookkeeping.

pub mod Adapt;
pub mod Cap;
pub mod Default;
pub mod Entry;
pub mod Record;
pub mod Retrieve;
pub mod Trend;
pub mod Window {
	//! How much evidence the adaptation requires before it acts.
	//!
	//! The window is the ledger (`super::Cap::Const` events at most); this is the
	//! floor below which the window is not read as a trend at all.
	pub mod Minimum;
}

use std::collections::{HashMap, VecDeque};

/// The chain-split switch, its adaptive segment-count bounds, and the
/// consequence ledger that moves them.
#[derive(Clone)]
pub struct Struct {
	/// Fine-grained chain splitting: rewrite chained shell commands
	/// (`a && b && c`) with segment markers and split the output into
	/// per-segment CCR entries, so the agent sees N compact previews
	/// instead of one giant blob. Struct default false (fix 2), matching
	/// the shipped config default; `Apply::Startup::Fn` resolves the TOML/env
	/// override (opt-in per session via `APHRODITE_CHAIN_SPLIT=1` or TOML
	/// `[compression] chain_split`). Env: `APHRODITE_CHAIN_SPLIT`, TOML:
	/// `[compression] chain_split`.
	pub Enable:bool,
	/// Current minimum segment count for chain splitting. Only chains with
	/// at least this many segments are rewritten. Starts at the configured
	/// floor (default 2, `SplitChain` already requires ≥2) and adapts within
	/// `[Floor, Maximum]` based on whether the agent actually retrieves the
	/// produced segment markers (consequence-driven learning). The threshold is
	/// machinery - never observable to the LLM (no directive text, no summary
	/// changes).
	pub Minimum:usize,
	/// Lower bound of the adaptive threshold: the configured initial value.
	pub Floor:usize,
	/// Upper bound of the adaptive threshold. Env:
	/// `APHRODITE_CHAIN_SPLIT_MAX_SEGMENTS`, TOML:
	/// `[compression] chain_split_max_segments`. Default 6.
	pub Maximum:usize,
	/// Consequence ledger: one entry per chain-split event recording how
	/// many segment markers were produced and how many distinct ones were
	/// later retrieved. Bounded ring (cap `ChainSplit::Cap::Const`); oldest
	/// evicted. `ChainSplit::Segments` maps each produced segment hash to its
	/// event id so a resolve can be attributed to the right event.
	pub Ledger:VecDeque<Entry::Struct>,
	/// Segment hash → split-event id, for retrieval attribution. A hash
	/// resolves at most once (removed after counting), so re-retrieving the
	/// same marker never double-counts.
	pub Segments:HashMap<String, usize>,
	/// Monotonic event id counter for `ChainSplit::Ledger`.
	pub Next:usize,
}
