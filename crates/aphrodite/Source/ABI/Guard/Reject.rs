//! The lazy rejection primitive.
//!
//! A predicate that has to produce an error is a `bool` that builds its error
//! only when it rejects. Writing it as `if Cond { bail!() }` at every call site
//! puts the boolean back in the consumer and lets a later editor drop one rule
//! of a sequence; writing it here keeps the boolean in one leaf and makes a
//! rejection sequence read as ordered `?` statements.
//!
//! It lives under `ABI::Guard` because the ABI is its only consumer, and because
//! `crate::Guard` is the BINARY's management-route auth boundary (`Main.rs`
//! declares it; `Library.rs` does not), so the library cannot reach it. The
//! style document's "move it to a top-level `Reject/` leaf once a second
//! non-ABI consumer appears" still stands - that move is a `Library.rs`
//! declaration, which is outside this module's ownership.

/// Reject when `Reject` holds, building `Error` only in that case.
///
/// `then` and not `then_some`: `then_some(Error())` would construct the error
/// on the accepted path too, which is the whole cost this primitive exists to
/// avoid. `map_or` turns the absence of a rejection into `Ok(())`.
///
/// The boolean decision survives exactly once - here. A validator composes
/// three of these with `?` and never mentions the predicate again.
pub(crate) fn Fn<E>(Reject:bool, Error:impl FnOnce() -> E) -> Result<(), E> { Reject.then(Error).map_or(Ok(()), Err) }
