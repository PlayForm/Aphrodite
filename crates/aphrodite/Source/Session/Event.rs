//! The per-tool-call telemetry ring.
//!
//! One event per call, capped at `Cap::Const` with front eviction - the
//! same eviction style as the marker catalog, so "oldest at index 0" holds for
//! both rings and readers do not have to remember two conventions.
//!
//! Events store hashes, never raw arguments: the ring feeds similarity and
//! error-loop detection, both of which compare digests, so raw args would be
//! PII in state for no analytic gain.
//!
//! - `Struct` - the ring's field and its seed.
//! - `Entry.rs` - one recorded call (the item).
//! - `Cap.rs` - the ring's cap.
//!
//! The per-tool-call telemetry ring's own field.
//!
//! Split out of `State::Struct` so the ring's readers and writers can take
//! `&mut Event::Struct` or `&Event::Struct`: phase detection, error-loop
//! breaking and the window statistics all scan the ring, and none of them needs
//! the marker catalog, the store or the configuration the session also carries.
//!
//! `Entry` is the item; this struct is the bounded collection.

pub mod Cap;
pub mod Entry;
pub mod Record;

use std::collections::VecDeque;

/// The bounded ring of per-call events (cap `Event::Cap::Const`, evict front).
///
/// `Default` is the seed: an empty ring.
#[derive(Clone, Default)]
pub struct Struct {
	/// Bounded ring of per-tool-call events (cap 200, evict front). Feeds phase
	/// detection, error-loop breaking, delta previews, checkpoints (P6-P11).
	pub Recent:VecDeque<Entry::Struct>,
}
