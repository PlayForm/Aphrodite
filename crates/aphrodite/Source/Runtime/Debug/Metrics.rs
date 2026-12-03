//! The metrics snapshot.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::Runtime::Debug::{
	Count::{Counters::Static as Counters, Enum as Counter},
	Timing::{
		Enum as TimingCat,
		Samples::Static as TimingN,
		Sum::Static as TimingSum,
	},
};

/// Snapshot the cumulative counters + timing averages as JSON (emitted on
/// each pre-turn line and surfaced in `AphroditeStats`).
///
/// Read-only and lock-free: every value is one relaxed load, so the snapshot is
/// a smear across a few microseconds rather than an instant. That is acceptable
/// for a counter report and is the reason it is never used as a correctness
/// check - only as telemetry.
pub fn Fn() -> serde_json::Value {
	let c = |Index:usize| Counters[Index].load(Ordering::Relaxed);
	let Avg = |Sum:&AtomicU64, n:&AtomicU64| -> f64 {
		let n = n.load(Ordering::Relaxed);

		// A sample count of zero is "no data", not a number: dividing by it would
		// report NaN for a category nothing has timed. `NonZeroU64` carries that
		// distinction as a value, so the division cannot run for it at all.
		std::num::NonZeroU64::new(n).map_or(0.0, |n| Sum.load(Ordering::Relaxed) as f64 / n.get() as f64)
	};

	serde_json::json!({
		"markers_created": c(Counter::MarkersCreated as usize),
		"compressions": c(Counter::Compressions as usize),
		"auto_expansions": c(Counter::AutoExpansions as usize),
		"live_containers": c(Counter::LiveContainers as usize),
		"engine_archives": c(Counter::EngineArchives as usize),
		"retrieves": c(Counter::Retrieves as usize),
		"retrieve_misses": c(Counter::RetrieveMisses as usize),
		"template_renders": c(Counter::TemplateRenders as usize),
		"tool_errors": c(Counter::ToolErrors as usize),
		"warnings": c(Counter::Warnings as usize),
		"timing": {
			"tool_transform_avg_us": Avg(&TimingSum[TimingCat::ToolTransform as usize], &TimingN[TimingCat::ToolTransform as usize]),
			"retrieve_avg_us": Avg(&TimingSum[TimingCat::Retrieve as usize], &TimingN[TimingCat::Retrieve as usize]),
			"pre_turn_avg_us": Avg(&TimingSum[TimingCat::PreTurn as usize], &TimingN[TimingCat::PreTurn as usize]),
			"render_avg_us": Avg(&TimingSum[TimingCat::Render as usize], &TimingN[TimingCat::Render as usize]),
		},
	})
}
