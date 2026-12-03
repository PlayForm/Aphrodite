//! The per-turn nudge pass: select the tasks worth speaking about, then render
//! and apply their plans.
//!
//! Three leaves, one per step, because each has its own invariant: `Select` owns
//! eligibility and the two-nudge ceiling, `Render` owns the sentences, and `Fn`
//! owns the push. The pass used to do all three in one backwards loop that
//! formatted inline and stopped by returning an error sentinel from a traversal.
//!
//! The `PreLLMCall` nudge entry point: plan, then apply.
//!
//! Bounded on purpose. Every nudge spends part of the per-turn directive budget,
//! so the pass emits at most two (newest-first) and a third running build cannot
//! crowd out the behavioural directives the turn needs.
//!
//! The plans are collected before anything is pushed, which is what makes the
//! selection a query over the task set instead of a mutation of the directive
//! queue interleaved with it: the tasks are read under one borrow, the pushes
//! happen under another.

pub mod Plan;
pub mod Polled;
pub mod Render;
pub mod Select;

use crate::{
	Context::Flow::Nudge::Push::Fn as PushNudge,
	Runtime::Poll::{
		Check::{Plan::Struct as Nudge, Render::Fn as Render, Select::Fn as Select},
		Registry::ReadFrom::Fn as ReadFrom,
	},
	Session::State::Struct as AphroditeState,
};

/// Check all background tasks and push ephemeral nudges for any that need the
/// agent's attention.
pub fn Fn(State:&mut AphroditeState) {
	let Plans:Vec<Nudge> = Select(&ReadFrom(&State.PollWorker.Tasks))
		.into_iter()
		.filter_map(Render)
		.collect();

	Plans.into_iter().for_each(|Plan| PushNudge(State, &Plan.Text, Plan.TtlTurns));
}
