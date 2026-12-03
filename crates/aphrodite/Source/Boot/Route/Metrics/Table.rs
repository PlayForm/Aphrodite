//! The exposition, in the order it is written.
//!
//! Implementation detail: `PLAIN` (constant) used only by `Counter`; `MODE` (constant) used only by `Counter`; `Counter` (private helper) used only by `Counter`.

use crate::Boot::Route::Metrics::{Entry, Kind, Label, Piece};

/// The label set every counter that is not broken down by mode carries.
const PLAIN:Label::Enum = Label::Enum::Plain;

/// The label set of the two request counters: the proxy mode, `unknown` when the
/// document does not name one.
const MODE:Label::Enum = Label::Enum::Document { Key:"mode", Path:&["mode"], Fallback:"unknown" };

/// One counter piece, spelled out once.
const fn Counter(Name:&'static str, Path:&'static [&'static str], Kind:Kind::Enum, Label:Label::Enum) -> Piece::Enum {
	Piece::Enum::Entry(Entry::Struct { Name, Path, Kind, Label })
}

/// The exposition, in the order Prometheus reads it.
///
/// This list is the whole answer to "which metrics exist": adding a counter is
/// one line here, and nothing else in the module changes. The order is the
/// document's own history - counters first, then the histogram, then the
/// per-section breakdowns - and is kept so a scrape diff stays empty.
pub const Const:[Piece::Enum; 27] = [
	Counter("aphrodite_requests_total", &["requests", "total"], Kind::Enum::Shown, MODE),
	Counter(
		"aphrodite_requests_compressed_total",
		&["requests", "compressed"],
		Kind::Enum::Shown,
		MODE,
	),
	Counter("aphrodite_tokens_saved_total", &["tokens_saved"], Kind::Enum::Shown, PLAIN),
	Counter("aphrodite_ccr_hits_total", &["ccr", "hits"], Kind::Enum::Shown, PLAIN),
	Counter("aphrodite_ccr_misses_total", &["ccr", "misses"], Kind::Enum::Shown, PLAIN),
	Counter("aphrodite_ccr_created_total", &["ccr", "created"], Kind::Enum::Shown, PLAIN),
	Counter(
		"aphrodite_tool_relay_calls_total",
		&["tool_relay_calls"],
		Kind::Enum::Shown,
		PLAIN,
	),
	Counter("aphrodite_cache_hits_total", &["cache", "hits"], Kind::Enum::Count, PLAIN),
	Counter("aphrodite_cache_misses_total", &["cache", "misses"], Kind::Enum::Count, PLAIN),
	Piece::Enum::Histogram,
	Counter(
		"aphrodite_compression_ratio_ema",
		&["compression_ratio_ema"],
		Kind::Enum::Ratio,
		PLAIN,
	),
	Counter(
		"aphrodite_inline_ccr_hits_total",
		&["inline_ccr", "hits"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_inline_ccr_misses_total",
		&["inline_ccr", "misses"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_tool_relay_success_total",
		&["tool_relay", "success"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_tool_relay_failure_total",
		&["tool_relay", "failure"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_notify_success_total",
		&["notify", "success"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_notify_failure_total",
		&["notify", "failure"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_upstream_errors_total",
		&["upstream_errors", "4xx"],
		Kind::Enum::Count,
		Label::Enum::Literal { Key:"code", Value:"4xx" },
	),
	Counter(
		"aphrodite_upstream_errors_total",
		&["upstream_errors", "5xx"],
		Kind::Enum::Count,
		Label::Enum::Literal { Key:"code", Value:"5xx" },
	),
	Counter(
		"aphrodite_upstream_timeouts_total",
		&["upstream_errors", "timeouts"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_upstream_connect_errors_total",
		&["upstream_errors", "connect_errors"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_sse_stream_errors_total",
		&["upstream_errors", "sse_stream_errors"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_ccr_store_entries",
		&["ccr_store", "entries"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_ccr_store_bytes",
		&["ccr_store", "bytes_approx"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_request_body_bytes_total",
		&["body_bytes", "request"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_response_body_bytes_total",
		&["body_bytes", "response"],
		Kind::Enum::Count,
		PLAIN,
	),
	Counter(
		"aphrodite_upstream_latency_seconds_total",
		&["upstream_latency_micros"],
		Kind::Enum::Seconds,
		PLAIN,
	),
];
