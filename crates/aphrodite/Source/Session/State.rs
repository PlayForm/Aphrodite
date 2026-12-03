//! Aphrodite internal state - mirrors plugins/aphrodite/_core/state.py
//! All session-scoped state lives here: inline store, conv index, markers,
//! counters.
//!
//! The tree is grouped by the concern that owns the data, not by the order the
//! fields appear in the struct:
//!
//! - `Struct` - the state itself: the composition and its seed,
//!   nothing else.
//! - `Identity/` - the three identity types the state's records are keyed by.
//! - `Template` - the `[templates]` section of the configuration.
//! - `Configuration/` - the resolved config the session mirrors.
//! - `ChainSplit/` - the Tier 1 teaching loop: events, attribution, adaptation.
//! - `Directive/` - loaded/active/ephemeral directives and the manual latch.
//! - `Event/` - the per-tool-call telemetry ring.
//! - `File/` - the referenced-files list.
//! - `Catalog/Marker/` - the recent-marker catalog.
//! - `PollWorker/` - the background-task deque and its master switch.
//! - `Store/` - the inline content store: LRU order and byte budget.
//! - `Turn/` - the turn counter, the scan cursor and the conversation index.
//! - `Test/` - the battery, split by area.
//!
//! Each domain directory owns one `Struct` - that domain's share of the session
//! state - plus the operations that touch it. `Struct` composes the
//! nine, so a function that needs one domain takes `&mut <Domain>::Struct`
//! instead of the whole state.
//!
//! Each bound lives with the structure it bounds (`Marker::Cap::Const`,
//! `Store::Entry::Cap::Const`, `Store::Budget::Const`, `ChainSplit::Cap::Const`),
//! so the file that enforces a cap is the file you edit to change it.
//!
//! Mutation ordering is a documented invariant, not an implementation detail:
//! `Store::Put` accounts bytes before the explicit eviction pass, and the LRU
//! cache is sized one larger than the entry cap so it never self-evicts behind
//! that pass. An interruption therefore degrades to "entry missing" rather than
//! "entry duplicated" or "byte total drifted". The `Test/` battery is the proof
//! of that ordering - it pins eviction order, the caps and the byte accounting.
//!
//! This facade declares the tree and re-exports the exact public names the
//! rest of the crate (and `aphrodite-hermes` via `Library.rs`) depends on.
//! Nothing else belongs in this file.
//!
//! The session state struct.
//!
//! `Struct` is a **composition**, not a bag of fields: one sub-struct
//! per domain, each in the directory that owns it. The reason is authority, not
//! tidiness - a function that records a marker needs the catalog and nothing
//! else, so it takes `&mut Marker::Struct`; the compiler then refuses it the
//! store, the turn counter and the configuration instead of trusting a reader to
//! notice it never touched them.
//!
//! A field's path is also its namespace. `Store::Struct::InlineStoreBytes` said
//! *store* twice, so inside the sub-struct each field is one word: the domain
//! segment carries the qualifier the field used to repeat.
//!
//! | Domain          | Owns                                                          |
//! | --------------- | ------------------------------------------------------------- |
//! | `Store`         | the inline content store: map, LRU order, both bounds         |
//! | `Marker`        | the recent-marker catalog and its delta counter               |
//! | `Event`         | the per-tool-call telemetry ring                              |
//! | `File`          | the referenced-files list, its tool set, its delta counter    |
//! | `Turn`          | the turn counter, the scan cursor, the conversation index     |
//! | `ChainSplit`    | the split switch, its adaptive bounds, the consequence ledger |
//! | `Directive`     | loaded/active/ephemeral directives and the manual latch       |
//! | `PollWorker`    | the background-task deque and its master switch               |
//! | `Configuration` | every value mirrored out of `aphrodite.toml`                  |
//!
//! No `impl` lives here. The operations live in the domain directory that owns
//! the data they touch, implemented on that domain's `Struct`.

use crate::Session::{
	Catalog::Marker::Struct as Marker,
	ChainSplit::Struct as ChainSplit,
	Configuration::Struct as Configuration,
	Directive::Struct as Directive,
	Event::Struct as Event,
	File::Struct as File,
	PollWorker::Struct as PollWorker,
	Store::Struct as Store,
	Turn::Struct as Turn,
};

/// Session state - one per loaded dylib instance.
///
/// `Clone` enables the hermes bridge's per-session registry: each new
/// session's state is a clone of a config-seeded template, so subagent
/// spawns inherit the same thresholds/directives without re-reading config.
/// Cloning is a deep copy of the (empty at seed time) CCR stores.
///
/// `Default` is the seed every session starts from - the state a session has
/// before `Apply::Startup::Fn` runs over it. Each domain seeds itself
/// (`Store::Default`, `Catalog::Marker::Default`, ...), so a domain's defaults live with
/// the domain that owns them and this type stays a composition, not a second
/// copy of the field list. Two values are deliberately NOT the shipped
/// configuration: `ChainSplit::Enable` and `Configuration::AutoExpand` start
/// false in their own `Default.rs` so the shipped default is reachable through
/// the config layer alone, and a missing config can never turn either feature
/// on.
#[derive(Clone, Default)]
pub struct Struct {
	pub Store:Store,
	pub Marker:Marker,
	pub Event:Event,
	pub File:File,
	pub Turn:Turn,
	pub ChainSplit:ChainSplit,
	pub Directive:Directive,
	pub PollWorker:PollWorker,
	pub Configuration:Configuration,
}
