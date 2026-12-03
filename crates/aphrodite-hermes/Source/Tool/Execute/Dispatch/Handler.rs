//! A tool handler: JSON args in, JSON result out.

use serde_json::Value;

/// A tool handler: JSON args in, JSON result out.
///
/// Non-capturing closures coerce to this, which is why a family can hand back a
/// `|args| {...}` literal. A handler may not panic - the C ABI wraps every call
/// in `catch_unwind`, so a panic degrades to an error JSON rather than aborting
/// the host process, but it also loses the caller's real result.
pub type Type = fn(args:&serde_json::Value) -> Value;
