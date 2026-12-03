//! `TestState` with a request-body limit set.

use super::TestState;
use crate::Transport::State::Struct as AppState;

// ── Pre-Rust port: `APHRODITE_MAX_REQUEST_BODY_SIZE` - the CappedBody
// extractor must reject over-limit bodies with 413 while reading, and
// `None` must keep today's no-cap behavior byte-identical. ──
/// `TestState` with `[compression] max_request_body_size` set to `n`, so the
/// `CappedBody` extractor has a live cap to enforce. `Some(n)` rejects a body
/// over `n` bytes with 413.
pub(crate) fn Fn(n:usize) -> AppState { AppState { BodyLimit:Some(n), ..TestState() } }
