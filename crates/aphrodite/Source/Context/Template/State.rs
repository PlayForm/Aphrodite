//! The process-global template registry.
//!
//! Three leaves, one singleton: the state struct (`Registry`), the cell that
//! holds it for the process (`Templates`), and the accessor every reader and
//! writer goes through (`Fn`). Splitting them means a new reader cannot
//! accidentally introduce a second `OnceLock` and a second registry.

pub mod Registry;
pub mod Templates;

use std::sync::RwLock;

use self::{Registry::Struct, Templates::Static as Templates};

/// The registry, initialised empty (no templates, no family) on first use.
///
/// An empty registry is the documented default: no `[templates]` section means
/// the hardcoded per-arm builders stay in charge. That is why the cell starts
/// with `None`/`None` rather than a default family - a default family with no
/// templates would still answer `None`, but it would make the "is anything
/// configured" question harder to read in a debug line.
pub(crate) fn Fn() -> &'static RwLock<Struct> {
	Templates.get_or_init(|| RwLock::new(Struct { Templates:None, Family:None }))
}
