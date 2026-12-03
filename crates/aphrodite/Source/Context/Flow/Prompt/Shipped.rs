//! Default first-turn session injection.
#![allow(non_upper_case_globals)]

/// Default first-turn session injection. Loaded from `[prompts] session_inject`
/// in aphrodite.toml; this constant is the fallback when the key is absent.
/// Rendered once (turn_counter == 0) by `Context::Flow::FirstTurn::Fn`, then
/// dropped. Empty string disables it entirely.
pub const Const:&str = "\
[APHRODITE] v{VERSION} active.
  This session is running with CCR compression. Tool outputs larger than a
  few hundred bytes are replaced with markers like <<<CCR:hash|type|size>>>.
  The marker is a handle to the content: aphrodite_retrieve(hash) returns
  the full original (sub-ms, local). Read the marker's type and size to
  decide whether the full content is needed; retrieve when your next action
  requires it, skip when the preview or type/size already answers. You can
  batch pending markers and retrieve selectively.
  Never re-read a file you already have a marker for. Use aphrodite_catalog
  to see stored entries, aphrodite_search to locate content by keyword, and
  aphrodite_prefetch for background file loads. Prefer granular retrieval
  over wholesale: pull the exact piece you need.
  Layer 2: per-turn catalog injected below each turn.
  Layer 3: load the aphrodite-tool-guide skill for full tool reference.";
