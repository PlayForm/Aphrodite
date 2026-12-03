//! Per-turn injected context - the single choke point every injection site
//! routes through.
//!
//! Before this module, three call sites composed the model-visible context
//! independently: the Hermes bridge `PreLLMCall` arm, the
//! `context_engine_pre_llm` tool, and core `Hook::LLM::Pre::Fn::Fn`. The bridge
//! sites never called `Directive::Build::Fn`, so the directives system was
//! invisible on the only path real sessions use (bug class 01-F3 / 04-F1).
//! Routing every site through one assembler makes the "bridge reimplements the
//! hook body and forks" failure mode unrepresentable.
//!
//! The tree is grouped by what a section IS, not by where it renders:
//! `Prompt/` owns the template strings and their renderer, `Retrieval/` and
//! `Engine/` own the opt-in guidance sections, `Nudge/` owns the ephemeral
//! one-shots, `FirstTurn` the one-shot orientation, `Turn/` the
//! assembler that orders and budgets them, `Section/` the small helpers the
//! assembler needs to talk about a section, and `Hash/`, `Signature/`,
//! `Window/` the turn-telemetry primitives. This facade declares and
//! re-exports; it defines nothing.
//!
//! What the model reads is the product. Section order, the exact strings and
//! the nudge lifetimes are behaviour, not presentation: "improving" a sentence
//! here changes the agent, and the compression machinery must stay invisible -
//! the injected text teaches retrieval vocabulary, never the mechanism.
//!
//! Schema index: the namespace over these 11 child modules; no definition of its own.

pub mod Engine {
	//! The context engine's contribution to a turn's injected context.

	pub mod Offload {
		//! Context-engine archiving: trigger, gate, and section wrapper.
		//!
		//! Three pieces, kept apart because they fail differently: `Archive.rs` decides
		//! whether the engine is consulted at all and whether anything was archived,
		//! `Section.rs` decides how a `Some`/`None` answer becomes text, and `Block.rs`
		//! sequences them. Collapsing them would make "the engine ran and archived
		//! nothing" indistinguishable from "the engine was never asked".

		pub mod Archive;
		pub mod Block;
		pub mod Section;
	}
}

pub mod FirstTurn;

pub mod Hash;

pub mod Nudge {
	//! Ephemeral one-shot nudges: queue, render, expire.
	//!
	//! Three leaves, one per lifecycle stage, because each has its own invariant:
	//! `Push` bounds how many can be queued, `Render` bounds how many can be seen,
	//! `Purge` bounds how long one survives. A bug in any of the three changes what
	//! the model reads on the next turn, and none of them is reachable from the
	//! other two.

	pub mod Purge;
	pub mod Push;
	pub mod Render;
}

pub mod Prompt {
	//! Prompt templates and their renderer.
	//!
	//! Two halves, deliberately apart: `Fallback` and `Shipped` own the compiled-in strings,
	//! `Render` owns the order that picks between a configured template and those
	//! strings. Keeping the text out of the renderer is what makes "the rendered
	//! prompt text is the product" auditable - a change to either half is a change
	//! to what the model reads.

	pub mod Fallback;
	pub mod Render;
	pub mod Shipped;
}

pub mod Retrieval {
	//! Opt-in guidance sections that teach retrieval vocabulary.
	//!
	//! Both are opt-in: an absent knob renders nothing, so a default install
	//! injects no extra bytes. Neither explains how a marker was produced - only
	//! what to do with one.

	pub mod AutoExpand;
	pub mod Guidance;
}

pub mod Section;

pub mod Signature {
	//! Turn-telemetry signatures: how a repeated call or a repeated error is
	//! recognised as the same one.
	//!
	//! `VolatileKeys` owns the volatile-key list, `Normalize` the argument hashing,
	//! `Error` the error hashing. They share the hash primitive in `Context::Flow::Hash` and
	//! nothing else - a change to one must not move the other's numbers.

	pub mod Error;
	pub mod Normalize;
	pub mod VolatileKeys;
}

pub mod Turn;

pub mod Window {
	//! Rolling-window aggregates over recorded tool events.

	pub mod Stats;
	pub mod Turn;
}

#[cfg(test)]
pub mod Test {
	//! Flow tests, split by behaviour family.
	//!
	//! One file per thing that can independently break: budget survival, the
	//! prompt renderer, each opt-in guidance section, the engine trigger, the
	//! always-present sections (first-turn orientation, poll-worker status), and
	//! the two telemetry primitives. The fixtures live in `Support`; nothing else
	//! is shared between areas, so a change in one area cannot mask a regression
	//! in another.

	mod Support;

	mod AutoExpand;
	mod Budget;
	mod EngineOffload;
	mod FirstTurn;
	mod PollStatus;
	mod Prompt;
	mod Retrieval;
	mod Signature;
	mod Window;
}
