//! `[compression] tool_threshold_token` (1 KB) - the size above which a body is compressed in token mode.

/// `[compression] tool_threshold_token` (1 KB) - the size above which a body is
/// compressed in token mode. Environment variable `APHRODITE_TOOL_THRESHOLD_TOKEN`
/// overrides it.
pub(crate) const Const:usize = 1024;
