//! Poll-worker auto-backgrounding: intercept slow tool calls and replace output
//! with a "poll worker" CCR marker so the agent can check progress asynchronously
//! via `process(action='poll')` instead of blocking on raw output.
//!
//! # Flow
//!
//! 1. A tool call (terminal, process, etc.) produces output.
//! 2. `Should::Entry` decides whether it is worth tracking; `Insert` builds the
//!    task and hands it to the `Registry`.
//! 3. `PreLLMCall` → `Check` selects the tasks worth a nudge and pushes one plan
//!    per task.
//! 4. When the agent calls `process(action='poll')`, `Update` decodes the result
//!    (`Decode`), applies it to the one task it names (`Apply`), and interprets the
//!    outcome (`Update::Interpret`) - storing the output and recording its marker
//!    on completion.
//! 5. `PostLLMCall` → `Expire` decides one retention fate per task and applies it.
//!
//! # The tree
//!
//! Every step of the flow owns one leaf directory, and a caller names the leaf
//! (`Registry::Admit::Fn`), so the file that defines an item is the only place
//! it is defined. The value types are the flow's vocabulary: `Event` (a decoded
//! poll), `Output` (the bounded accumulator), `Select` (the two selections),
//! `Apply` (the applied poll: `Progressed` or `Completed`, each owning what it
//! produced), `Completion` (the storeable form) and `Registry` (the set and the
//! operations allowed to change it).
//!
//! There is no `Transition` value: what a poll did to a task is the `Outcome` it
//! produced, and "it applied to no task" is `Apply::Fn`'s `None`. The old three-variant
//! transition carried an `Ignored` arm that no caller could reach, because only a
//! running task is ever selected.
//!
//! Nothing outside `Registry` pushes, removes or retains: capacity, deduplication
//! and eviction order used to be re-derived by four modules and are now decisions
//! of one.
//!
//! Schema index: the namespace over these 16 child modules; no definition of its own.

pub mod Apply;
pub mod Check;
pub mod Completion;
pub mod Decode;
pub mod Event;
pub mod Expire;
pub mod Insert;
pub mod Marker;
pub mod Output;
pub mod Registry;
pub mod Select {
	//! Two selections with different questions: which task a poll belongs to, and
	//! which task makes room when the registry is full.

	pub mod Eviction;
	pub mod Priority;
	pub mod Target;
}
pub mod Should {
	//! The backgrounding decision, split by what each hook can observe.
	//!
	//! Three questions, three owners: `Floor` asks whether the output is worth
	//! tracking at all, `Command` asks whether the command is backgroundable (a
	//! known-slow prefix, or any command when `poll_worker_all` is on), and `Plan`
	//! is the answer - the identity and the label the task will carry. `Entry`
	//! holds the two public predicates and composes them, so a divergence between
	//! the pre-execution hook and the post-execution one stays a difference of
	//! inputs rather than a difference of rules.
	//!
	//! The split exists because the table has one owner - a second copy of it is how a
	//! command starts backgrounding on the pre-hook and not the post-hook.

	pub mod Command;
	pub mod Entry {
		//! The two public backgrounding predicates.
		//!
		//! They differ only in what they can see: `After` runs after the tool
		//! produced output and can therefore also apply the minimum-size floor, while
		//! `Before` runs before execution and only has the command. Both are
		//! the same decision - a known-slow command, or any command under
		//! `poll_worker_all` - so neither may grow a second heuristic of its own.
		//!
		//! The two entry points that decide whether a tool call becomes a poll worker.

		pub mod After;
		pub mod Before;
		pub mod Project;
	}
	pub mod Floor;
	pub mod Plan;
}
pub mod Status;
pub mod Task;
pub mod Update;

#[cfg(test)]
mod Test {
	//! Poll-worker test suite, split by the leaf each test exercises.
	//!
	//! Every area file imports its subject explicitly rather than leaning on a
	//! `use super::*` glob: the module tree is the contract, so a test that reaches across
	//! areas is visible in its import list.

	mod Apply {
		//! What a poll does to a task, as distinct outcomes rather than a boolean.
		//!
		//! Three facts have to stay separable: a poll that names no task of ours (not
		//! consumed), one that moved a running task along (consumed, nothing stored), and one
		//! that finished it (consumed, output moved out). The first is `Apply::Fn`'s `None`; the
		//! other two are the two `Outcome` variants, and each owns exactly what its case has -
		//! so a completion cannot be prepared from a progress result, and a progress result
		//! cannot carry a buffer.

		mod Transitions;
	}
	mod Check;

	mod Expire {
		//! Expiry: the staleness marking the turn gap drives, and the one decision per task
		//! that replaces the two passes.

		mod Decision;
		mod Marking;
	}
	mod Insert;
	mod Marker;

	mod Output {
		//! The accumulator's own contract, at a bound a test can count in bytes.

		mod Boundary;
	}

	mod Registry {
		//! The set's own rules: eviction order and the capacity bound.

		mod Capacity;
		mod Eviction;
	}
	mod Should;
	mod Status;

	mod Update {
		//! Poll ingestion, split by what it proves: `Ingest/` covers exit-code detection
		//! and output accumulation, `Live/` covers the live-container progress surface and
		//! the instant-marker contract, `Attribution/` covers which task a poll applies
		//! to, and `Cap/` covers the accumulator's bound.

		mod Attribution;
		mod Cap;
		mod Ingest;
		mod Live;
	}
}
