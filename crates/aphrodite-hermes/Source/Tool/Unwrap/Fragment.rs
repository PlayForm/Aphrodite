//! Whether a string field reads as prose or as an embedded JSON payload.
//!
//! Two envelope matchers ask the same question - an `error` or priority field
//! whose value is a nested object would preview as its own `{`/`[` fragment
//! instead of the payload it belongs to - so the test lives here once rather
//! than twice.

/// True when `Text` is non-empty prose rather than an embedded JSON payload.
///
/// An empty string carries no content, and a leading `{`/`[` means the field
/// restates a structure the caller already has - neither is a payload worth
/// surfacing, so both fall through to the next matcher (or to the caller's own
/// classification of the raw content).
pub(crate) fn Fn(Text:&str) -> bool { !Text.is_empty() && !Text.starts_with('{') && !Text.starts_with('[') }
