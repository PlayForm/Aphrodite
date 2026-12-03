//! CCR marker resolution - the read half of the marker wire format.
//!
//! Port of `plugins/aphrodite/_resolve.py`. A stored hash comes back to the model in two
//! shapes - an explicit retrieve, which must return the content the hash names, and
//! auto-expand, which may only inline it when it fits - and both land here. So this module
//! owns the whole answer to "what does this marker mean now".
//!
//! The tree separates the questions the resolver asks, because each one fails in a different
//! direction:
//!
//! - `Expand` - the public entry point: expand a hash through every nesting level, and
//!   record the retrieval metric while doing it.
//! - `One` - one hash, one store lookup, no unpacking.
//! - `Recursive/` - the cycle-safe walk over nested markers, and its size-bounded
//!   auto-expand variant.
//! - `Traversal` - the state ONE expansion owns: its cache, its path, its budget. The walk
//!   cannot reach the rest of the process state, which is what makes the guard per-expansion
//!   rather than a convention.
//! - `Expansion` - what a walk produced: the entry as loaded, or the entry fully expanded.
//! - `Halt` - why it produced nothing: the hash is absent, or a bounded expansion abandoned
//!   its output.
//! - `Nested` - what one occurrence became: replaced, left as written, or abandoned.
//! - `Filter` - narrowing resolved content to the lines a query asked for, with `Match` as
//!   the line scan and `Fold` as the case fold it applies (the retrieve endpoint filters
//!   through the same scan).
//! - `Parse/` - the marker grammar: the two delimiters, hash extraction, the occurrence the
//!   scanner produces, and the tolerance policy for text that is not a usable reference.
//! - `Test/` - the battery, split by area.
//!
//! Nothing here compresses, rewrites or re-stores content. Resolution is a pure read, and the
//! one bug this module exists to prevent is a resolve that silently alters the bytes it was
//! asked to return.
//!
//! Schema index: the namespace over these 11 child modules; no definition of its own.

pub mod Expand;
pub mod Expansion;
pub mod Filter;
pub mod Halt;
pub mod Nested;
pub mod One;

pub mod Parse {
	//! The marker grammar - reading `<<<CCR:hash|type|size>>>` back apart.
	//!
	//! The grammar is a wire format shared with the model: the marker builder writes it, the
	//! resolver reads it, and both sides must agree byte for byte. So the delimiters live in
	//! exactly two files, hash extraction lives in one, the scanner that finds markers in
	//! arbitrary text lives in one, and what a marker-shaped region that is NOT a usable
	//! reference means lives in [`Tolerance`] - one policy, one place.
	//!
	//! An occurrence is an [`Occurrence::Struct`]: a span, the marker text and the hash,
	//! all borrowed from the document they were found in. That is what lets the walk build its
	//! output in one pass instead of re-searching text it has already written.
	//!
	//! It is not a tokenizer and it does not validate hashes - `Marker::Parse` owns validity;
	//! this module finds the shape and pulls the first field out of it. Nothing here is public
	//! API: the delimiters and the readers are crate internals, and a caller outside the resolver
	//! has no business assuming the grammar's spelling.
	pub mod Find;
	pub mod Hash;
	pub mod Occurrence;
	pub mod Prefix;
	pub mod Suffix;
	pub mod Tolerance;
}

pub mod Query {
	//! The line scan both query filters share, and the case fold it applies.
	//!
	//! `Match` returns the lines that contain a lowercased query; `Fold` is which lowercasing
	//! it compares against. They live outside `Filter.rs` because that file's public path is its
	//! one item (`Session::Resolve::Filter::Fn`), and these are two more items - so they get their own
	//! domain name rather than a directory level inserted above the contract.
	pub mod Fold;
	pub mod Match;
}

pub mod Recursive;
pub mod Traversal;

#[cfg(test)]
mod Test {
	//! Test battery for the resolver, split by area.
	//!
	//! These pin the resolution contract: what a marker parses to, what a filter keeps and
	//! drops, what a single lookup returns, what an expansion produces, what the recursive walk
	//! does at a cycle or a depth limit, and what the grammar-tolerance policy does with text
	//! that is not a usable reference. They are the reason the split into one-item-per-file was
	//! allowed at all - a green run before and after is the proof that nothing but the layout
	//! changed. No test here may be weakened to fit a refactor: each one names a bug that already
	//! happened once.
	mod Expand;
	mod Filter;
	mod Marker;
	mod One;
	mod Properties;
	mod Recursive;
	mod Tolerance;
}
