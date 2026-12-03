//! `[compression] auto_expand_limit` (100 KB) - content at or below this size is resolved inline instead of marker-emitted when auto-expand is enabled.

/// `[compression] auto_expand_limit` (100 KB) - content at or below this size is
/// resolved inline instead of marker-emitted when auto-expand is enabled.
/// Environment variable `APHRODITE_AUTO_EXPAND_LIMIT` overrides it. Matches the
/// Hermes-side
/// `AphroditeState` default in `state/mod.rs` so the two consumers agree out of
/// the box.
pub(crate) const Const:usize = 102400;
