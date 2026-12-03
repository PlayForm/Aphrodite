//! Byte cap on a non-streaming response body (64 MB, report 02-T10).

/// Byte cap on a non-streaming response body (64 MB, report 02-T10). A single
/// buffered `.bytes().await` can exhaust memory if the upstream returns a huge
/// body (e.g. a full codebase in a single completion). Streamed (SSE) responses
/// bypass this limit entirely - they are chunked at the protocol level.
pub(crate) const Const:usize = 64 * 1024 * 1024;
