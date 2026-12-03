//! Tasks older than this many turns without a poll are considered stale

/// Tasks older than this many turns without a poll are considered stale
/// and auto-expired at `PostLLMCall`.
pub const Const:usize = 8;
