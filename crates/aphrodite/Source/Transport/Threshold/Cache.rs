//! Compiled-in compression defaults and the two response-body caps.
//!
//! These are the floor of the threshold precedence chain: every value here can
//! be overridden at runtime, and each one documents why its number is what it
//! is. They are constants rather than config keys because they are the
//! fallback that must exist before any config file has been read.
//!
//! Each name carries the word the resolved `Threshold::Struct` field carries -
//! `Cache`, `Token`, `Inline` - because this module is where their precedence
//! chain bottoms out; the caps say `Cap`, the initial values say `Initial`,
//! and the unit lives in the doc comment.

/// `[compression] tool_threshold_cache` (8 KB) - the size above which a body is
/// compressed in cache mode. Environment variable `APHRODITE_TOOL_THRESHOLD_CACHE`
/// overrides it.
pub(crate) const Const:usize = 8192;
