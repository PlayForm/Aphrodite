//! Session lifecycle - port of `plugins/aphrodite/_hooks/session.py`.
//!
//! Manages the turn counter, the conversation index, the referenced-file list,
//! the message scan cursor and the marker-at-end-of-turn archive. The state is
//! process-global and survives a session, so every field here is either reset
//! by `Start` or bounded by the leaf that writes it; a field that is neither
//! leaks one conversation into the next.
//!
//! `Catalog` and `Engine` are the two leaves the Flow assembler reaches into
//! directly: the catalog because it renders a section, the engine because it
//! mutates the history before that section is written. Everything else is
//! lifecycle plumbing called from the hooks. This facade declares and
//! re-exports; it defines nothing.
//!
//! Schema index: the namespace over these 20 child modules; no definition of its own.

pub mod Archive;
pub mod Catalog;
pub mod ChainSplit;
pub mod Configuration;
pub mod Directive;
pub mod Engine;
pub mod Event;
pub mod File;
pub mod Identity;
pub mod Index;
pub mod Marker;
pub mod PollWorker;
pub mod Resolve;
#[cfg(feature = "proxy")]
pub mod Retrieve;
pub mod Start;
pub mod State;
pub mod Store;
pub mod Template;
pub mod Turn;

#[cfg(test)]
pub mod Test {
	//! Session tests, split by area.
	//!
	//! Each file owns one behaviour family: start-of-session reset, the turn
	//! counter, the conversation index and its eviction, the delta catalog, and
	//! the context engine. The engine area carries its own fixtures because its
	//! "did the state change at all" assertions are specific to it.

	mod Archive;
	mod Catalog;
	mod CatalogOutput;
	mod ChainSplit;
	mod Engine;
	mod File;
	mod Marker;
	mod Start;
	mod Store;
	mod Turn;
}
