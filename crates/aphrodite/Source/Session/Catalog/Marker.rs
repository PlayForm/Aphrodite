//! The recent-marker catalog.
//!
//! Every marker the engine emits is recorded here so later turns can render a
//! catalog of what is retrievable. The ring is bounded and front-evicting, so
//! index 0 is always the oldest survivor - the catalog renderer and the delta
//! counters depend on that, not on insertion order.
//!
//! `Entry` is `serde::Serialize` because `AphroditeCatalog` hands it
//! straight to the model as JSON; its field names are therefore part of a wire
//! shape and stay `snake_case`.
//!
//! - `Struct` - the catalog's fields - the ring and the delta counter - and
//!   their seed.
//! - `Entry.rs` - one catalog entry (the item).
//! - `Record.rs` - the mutation that records one marker.
//! - `Cap.rs` - the ring's cap.
//!
//! The recent-marker catalog's own fields.
//!
//! Split out of `State::Struct` so a function that only reads the catalog can
//! take `&Catalog::Marker::Struct`: rendering a catalog, deciding whether new markers
//! arrived this turn, and recording one all need the ring and the delta counter,
//! and nothing else the session carries.
//!
//! `Entry` is the item; this struct is the collection and its bookkeeping.

pub mod Cap;
pub mod Entry;
pub mod Record;

use std::collections::VecDeque;

/// The marker catalog: the bounded ring of recorded markers and the counter the
/// catalog renderer uses to emit a delta line only when something is new.
///
/// `Default` is the seed: an empty ring, a zero counter.
#[derive(Clone, Default)]
pub struct Struct {
	/// Recent CCR markers for catalog: [{hash, type, size, preview, turn}].
	/// `VecDeque` (fix 6): `Record` pushes back and pops the front
	/// while over `Marker::Cap::Const`, so the oldest marker always sits at
	/// index 0.
	pub Recent:VecDeque<Entry::Struct>,
	/// Number of markers the last time catalog_summary rendered, so we emit a
	/// delta line only when new markers arrived this turn. Zero-initialized;
	/// reset on session start. Stops the prompt-cache-poisoning repetition of
	/// the same 5 previews every turn.
	pub Emitted:usize,
}
