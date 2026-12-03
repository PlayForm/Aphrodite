//! DEV-ONLY pre-turn debug line.
//!
//! Emitted only while the debug logger is on, and only for the sections that actually
//! survived the budget - logging the candidates would report a turn the model never
//! saw. Nothing here contributes a byte to the injected context; it is
//! instrumentation, and the `T0` option is how the whole block costs one atomic load
//! when the logger is off.
//!
//! The optional timing is `inspect`ed rather than matched: there is no "logger off"
//! branch to take, only a value that may not be there.

use crate::{
	Context::Flow::Section::{Label::Fn as SectionLabel, Struct as Section},
	Session::State::Struct as AphroditeState,
};

/// Emit the `pre_turn_sections` line: one label + byte size per surviving section, the
/// flow budget, the floor, and the cumulative metrics snapshot.
pub(crate) fn Fn(State:&AphroditeState, T0:Option<std::time::Instant>, Budget:usize, Floor:usize, Sections:&[Section]) {
	let _ = T0.inspect(|T0| {
		let Us = T0.elapsed().as_micros() as u64;
		crate::Runtime::Debug::Timing::Add::Fn(crate::Runtime::Debug::Timing::Enum::PreTurn, Us);
		let Secs:Vec<serde_json::Value> = Sections
			.iter()
			.map(|Section| serde_json::json!({"label": SectionLabel(&Section.Text), "bytes": Section.Text.len()}))
			.collect();
		crate::Runtime::Debug::Log::At::Fn(
			State.Configuration.DebugLevel,
			"pre_turn_sections",
			&[
				("turn", State.Turn.Counter.to_string()),
				("budget", Budget.to_string()),
				("always_survive", Floor.to_string()),
				("sections", serde_json::to_string(&Secs).unwrap_or_default()),
				("pending_markers", State.Marker.Recent.len().to_string()),
				("metrics", crate::Runtime::Debug::Metrics::Fn().to_string()),
				("elapsed_us", Us.to_string()),
			],
		);
	});
}
