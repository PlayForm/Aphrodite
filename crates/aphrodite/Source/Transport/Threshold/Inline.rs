//! `[compression] inline_threshold` (256 B) - content below this size is stored in the inline map instead of the SQLite/in-memory CCR backends, avoiding round-trip overhead.

/// `[compression] inline_threshold` (256 B) - content below this size is stored
/// in the inline map instead of the SQLite/in-memory CCR backends, avoiding
/// round-trip overhead. Environment variable `APHRODITE_INLINE_THRESHOLD` overrides
/// it.
pub(crate) const Const:usize = 256;
