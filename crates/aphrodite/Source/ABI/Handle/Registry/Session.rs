//! One session's state behind its own lock, as the table stores it.

use std::sync::{Arc, Mutex};

use crate::Session::State::Struct as AphroditeState;

/// One session's state behind its own lock, as the table stores it.
///
/// A type alias, not a wrapper: the table's value is exactly "that session's
/// mutex" and a newtype around it would be a second name for the same thing
/// with nothing to enforce. The invariant that matters - the outer table lock
/// is only ever held long enough to look this up and clone it, never across a
/// hook or tool body - is enforced by `With`, which is the only way in.
pub(crate) type Type = Arc<Mutex<AphroditeState>>;
