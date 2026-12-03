//! The process-global handle table.
//!
//! `Struct` owns every piece of the table's policy: when it is initialised, how
//! an id is allocated, what a collision means, how a poisoned lock is recovered,
//! and how a lookup resolves. Consumers call `Allocate`, `Resolve` or `Remove`
//! and never see the `Option`, the `HashMap` or the guard - the `Option` in
//! particular existed only so the static could stay `const`, and every consumer
//! that had to unwrap it was paying for a representation decision it did not
//! make.
//!
//! The registry's fields.

pub mod Allocate;
pub mod Handles;
pub mod New;
pub mod Remove;
pub mod Resolve;
pub mod Session;
pub mod With;

use std::{
	collections::HashMap,
	sync::Mutex,
};

/// The process-global handle table: a caller's handle to that session's state.
///
/// `Sessions` is `None` until the first allocation so the static stays `const`
/// without requiring a heap allocation at load time; `With` initialises it on
/// first use and no consumer sees the `Option`.
///
/// `Next` is the id counter. It is a separate mutex from `Sessions` because
/// allocation must not serialise lookups: a session resolving its own handle
/// while another session is being created is the common case at startup.
///
/// Each session's state lives behind its own `Arc<Mutex<..>>` (F4/T6, report
/// 06) rather than directly in the map: previously one global lock serialized
/// every session's every call - two different agent sessions could not
/// classify/compress concurrently at all, even though they share nothing.
pub(crate) struct Struct {
	pub(in crate::ABI::Handle::Registry) Sessions:Mutex<Option<HashMap<usize, Session::Type>>>,
	pub(in crate::ABI::Handle::Registry) Next:Mutex<usize>,
}
