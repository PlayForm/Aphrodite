//! Byte cap on a body cached in `ResponseCache` (1 MB).

/// Byte cap on a body cached in `ResponseCache` (1 MB). The cache is
/// count-bounded (128 entries via LRU) but not byte-bounded (report 06 F7) -
/// without this, 128 large completions (e.g. big code-generation responses)
/// could hold well over 100 MB resident for a cache whose only purpose is
/// avoiding a repeat upstream round-trip on an identical request.
pub(crate) const Const:usize = 1024 * 1024;
