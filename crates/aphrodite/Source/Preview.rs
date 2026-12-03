//! Preview: the preview test harness not yet moved under `Content`.
//!
//! The preview arms and their shared input, type, state, limit, language and text
//! utilities now live in `Content`, as do the line predicates, summaries and
//! renderers; this file declares the test subtree that still does.

#[cfg(test)]
pub mod Test;
