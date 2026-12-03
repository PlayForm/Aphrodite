//! Tool dispatch - routes Hermes tool calls to aphrodite core functions.
//!
//! Each Hermes tool (`aphrodite_compress`, `aphrodite_retrieve`, ...) has a
//! handler here that parses args, operates on the current session's state
//! (see [`crate::Session::With::Shared::Fn`]), and returns a JSON result. Tools carry no
//! `session_id` in their args, so [`crate::Session::With::Shared::Fn`] resolves the
//! session from `Debug::Session::Last::Fn()` (the current turn's session, set by
//! `pre_llm_call`) and locks ONLY that session's state with a bounded lock -
//! content compressed by a hook or `aphrodite_compress` stays resolvable by
//! `aphrodite_retrieve` for that session, and a session whose lock is wedged
//! by an abandoned worker degrades to a throwaway template clone instead of
//! blocking the gateway (fail-open, never block).
//!
//! Layout: `Execute/Dispatch` owns the name -> handler entry point, `Register/` owns
//! the name -> handler table (one leaf per tool family), `Arg` the shared
//! argument reader, `Unwrap/Read` the guarded file read behind
//! `aphrodite_retrieve(path=...)`, `Unwrap` the Hermes-envelope unwrapper and
//! `Execute/Compress` the store-and-marker step they share. Each leaf owns one item
//! named by its kind; this facade declares children and keeps the two old item
//! names alive for callers.
//!
//! Schema index: the namespace over these 6 child modules; no definition of its own.

mod Arg;
pub(crate) mod Execute {
	pub(super) mod Compress;
	pub mod Dispatch;
}
mod Register;
pub mod Schema;
pub(crate) mod Unwrap;

#[cfg(test)]
mod Test {
	//! Unit tests for tool dispatch, split by area.
	//!
	//! Each area owns one failure mode: the envelope heuristics (preview/type only),
	//! the store-and-marker round trip (retrieval must stay lossless), the preview
	//! collapse family, the guarded path read (a security boundary), and the per-tool
	//! handlers whose output shape other code depends on.

	mod Catalog;
	mod Collapse;
	mod Directive;
	mod Registry;
	mod Retrieve;
	mod Roundtrip;
	mod Stats;
	mod Unwrap;
}
