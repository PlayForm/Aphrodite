//! Prefetch - background file loading into CCR.
//! Port of plugins/aphrodite/_hooks/prefetch.py
//!
//! Agent-agnostic: any agent can preload files into the compression store
//! before they're needed, avoiding round-trips during critical paths.
//!
//! The module is split along the lock boundary that gives it its value:
//! `Read/` does all the I/O with no state access, `Prepare` classifies the bytes and
//! derives their identity and preview with no state access either, `Apply` stores and
//! records with no I/O, `Report` renders the answer with no mutation authority, and
//! `Files` composes them for callers that already hold the lock. `Arrival` and
//! `Clock` carry the live-container arrival model, `Status/` renders the schedule, and
//! `Outcome` is the vocabulary the read half hands to `Insert`.
//!
//! This facade only declares. A caller names the leaf
//! (`Prefetch::Files::Fn::prefetch_files`), so the file that defines an item
//! is the only place it is defined.
//!
//! Schema index: the namespace over these 13 child modules; no definition of its own.

pub mod Apply;
pub mod Arrival;
pub mod Clock;
pub mod Files;
pub mod Insert;
pub mod Outcome;
pub mod Prepare;
pub mod Prepared;

pub mod Read {
	//! The read half of prefetch: decide what may be read, then read it.
	//!
	//! Three leaves, in the order they run: `Maximum` holds the size cap,
	//! `Guard` absolutizes the path, `Refuse` applies the denylist, and
	//! `Entry` performs the read. None of them touch state, which is what lets
	//! the caller do all the I/O before taking the lock.

	pub mod Content;
	pub mod Entry;
	pub mod Guard;
	pub mod Maximum;
	pub mod One;
	pub mod Refuse;
}

pub mod Record;
pub mod Report;
pub mod Status;

#[cfg(test)]
mod Test {
	//! Prefetch test suite, split by the leaf each test exercises.
	//!
	//! `Refuse` is the security suite and is kept as its own file so the guard's
	//! proof is never buried among ordinary I/O tests: every arm of
	//! `Refuse` (`.env`, `auth.json`, `~/.ssh`, the Hermes home, non-file
	//! paths) has a test here, and the off-path status contract has its own file
	//! so a byte-identity regression cannot hide behind a passing load test.

	mod Arrival;
	mod Files;
	mod Refuse;
	mod Status;
}
