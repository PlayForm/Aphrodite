//! Chunking for live containers: the target policy and the iterator it cuts with.
//!
//! Two items, because they answer different questions: `Policy` says what a
//! chunk IS - a target size, cut at or beyond it, never zero - and `Iter`
//! produces the chunks without collecting them. The container enumerates, stores
//! and counts in one pass, so no descriptor vector is built and thrown away.

pub mod Iter;
pub mod Policy;

/// Target byte size of one live-container chunk.
///
/// Chunking cuts on UTF-8 char boundaries, so a chunk may be a few bytes under
/// this when a multi-byte character straddles the boundary. Zero is not a valid
/// value: a policy built from it yields no chunks, and the install pass then
/// degrades the container to a plain entry.
pub(crate) const Const:usize = 1024;
