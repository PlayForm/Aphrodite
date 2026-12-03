//! The inline content store - the session's retrieval source of truth.
//!
//! Everything an agent can later retrieve lives here, keyed by hash. Two
//! bounds apply at once and both must be enforced by the same eviction pass:
//!
//! - **Entry count** (`Entry::Cap::Const`) - the historical cap.
//! - **Bytes** (`Budget::Const`) - added by report 05 F11, because
//!   the entry cap alone let 500 entries of up to 16MB each reach multi-GB.
//!
//! The ordering inside `Put.rs` is the invariant that keeps both honest: the
//! running byte total is updated *before* the eviction pass, and the LRU cache
//! is sized one larger than the count cap so it can never self-evict an entry
//! that the pass would have accounted for. Get that backwards and the byte
//! total drifts from the map, which shows up as an entry that is present but
//! unretrievable, or a total that never comes back under budget.
//!
//! - `Struct` - the store's fields: the map, its LRU order, both bounds.
//! - `Default.rs` - the seed: an empty map, its order, both bounds.
//! - `Set.rs` - the byte-budget setter.
//! - `Budget.rs` - the default byte budget.
//! - `Entry/Cap.rs` - the entry-count cap.
//! - `Evict.rs` - the single eviction pass both bounds share.
//! - `Put.rs` - insert/overwrite with accounting.
//! - `Get.rs` - lookup with LRU promotion.
//! - `Contains.rs` - non-promoting membership test.
//!
//! The inline content store's own fields.
//!
//! Split out of `State::Struct` so a function that only touches the store can
//! take `&mut Store::Struct` instead of the whole session state. Inserting a
//! blob needs the map, its LRU order and the two bounds - none of the marker
//! catalog, the turn counter or the configuration the session also carries.
//!
//! Field comments are load-bearing: they record why a structure was chosen
//! (`HashMap` + `LruCache` over a `VecDeque`) and which bug a later change would
//! reintroduce by "simplifying" it.

pub mod Budget;
pub mod Contains;
pub mod Default;
pub mod Entry {
	//! The inline store's entry-count bound.
	//!
	//! Separate from the byte budget (`super::Budget::Const`) because the two
	//! bounds are enforced by one eviction pass but tuned for different reasons:
	//! the count is the historical cap, the bytes exist because the count alone
	//! never bounded memory.
	pub mod Cap;
}
pub mod Evict;
pub mod Get;
pub mod Put;
pub mod Set;

use std::collections::HashMap;

/// The inline content store: `{hash: content}`, its LRU order, and the two
/// bounds the one eviction pass enforces.
///
/// `Clone` is derived because a session's state is cloned from the
/// config-seeded template (see `State::Struct`); at seed time every store is
/// empty, so the clone is cheap.
#[derive(Clone)]
pub struct Struct {
	/// Inline content store: {hash: content}. The `HashMap` gives O(1)
	/// get/put/contains (was an O(n) `VecDeque` linear scan per op - bug
	/// 18-P14); `Store::Order` preserves LRU recency so eviction can drop
	/// the least-recently-used entry in O(1).
	pub Map:HashMap<String, String>,
	/// LRU recency order of `Store::Map` keys (unit values). Capacity is
	/// `Store::Entry::Cap::Const + 1` so the cache never self-evicts before
	/// the explicit `Evict` pass in `Put` (fix 1: previously a
	/// `VecDeque` whose promotion/upsert needed an O(n) `retain` scan).
	pub Order:lru::LruCache<String, ()>,
	/// Running total of `content.len()` across every entry in `Store::Map`,
	/// maintained incrementally by `Put` so eviction doesn't
	/// need an O(n) rescan on every insert (report 05 F11).
	pub Bytes:usize,
	/// Byte budget for `Store::Map`; entries are evicted from the back
	/// (oldest/least-recently-used) until the running total is at or under
	/// this, in addition to the existing entry-count cap
	/// (`Store::Entry::Cap::Const`). Defaults to `Store::Budget::Const`; see
	/// `Set`.
	pub Budget:usize,
}
