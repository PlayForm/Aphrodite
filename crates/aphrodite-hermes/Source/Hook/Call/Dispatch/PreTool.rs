//! The `pre_tool_call` arm: the one hook that can rewrite a call before it runs.
//!
//! Two rewrites live here, both returning `{"action": "modify", "args": ...}`:
//! auto-backgrounding a long command, and rewriting a chained command with
//! per-segment markers so `transform_tool_result` can split the output later.
//! Everything else returns `null` (pass through). A rewrite is the only way this
//! hook can change what Hermes executes, so each branch must be provably
//! narrower than the original call - never rewrite a call the feature does not
//! cover.
//!
//! The two COMPOSE: one `modify` can carry both, so `poll_worker_all` does not
//! silently disable chain splitting by taking the branch first. The background
//! predicate reads the ORIGINAL command - its label is model-facing, and the
//! rewrite contains segment markers - while the rewritten command is what runs.
//!
//! `process(action='poll')` is deliberately excluded from backgrounding: it is
//! already a check call, and backgrounding it would replace a cheap poll with a
//! process handle.

use aphrodite::Session::State::Struct as AphroditeState;

use crate::Hook::Call::Input::Struct;

/// Handle `pre_tool_call`: emit the dev-only pre-tool line, then apply at most
/// one rewrite (backgrounding, then chain splitting) or pass through.
///
/// Both rewrites are values resolved BEFORE the decision to use one: each is an
/// `Option` whose `None` means "this rewrite does not apply", and `or` picks the
/// first that does. Neither can rewrite a call it does not cover, because a
/// rewrite only exists where its own guard produced one.
pub(crate) fn Fn(State:&mut AphroditeState, Input:&Struct) -> serde_json::Value {
	// DEV-ONLY debug logger (crate::Debug): pre-tool line with the tool name,
	// args byte size, effective thresholds, and the expected compression path
	// (the transform arms log the actual outcome).
	let Tool = Input.Parsed.get("tool_name").and_then(|v| v.as_str()).unwrap_or("unknown");
	let Bytes = Input.Parsed.get("args").map(|Args| Args.to_string().len()).unwrap_or(0);
	let Expected = crate::Configuration::Path::Fn(State, Tool, &Input.Parsed);
	crate::Debug::Log::Bridge::Fn(
		State,
		&crate::Debug::Session::Last::Fn(),
		"pre_tool",
		&[
			("tool", Tool.to_string()),
			("args_bytes", Bytes.to_string()),
			("tool_threshold", State.Configuration.ToolThreshold.to_string()),
			("terminal_threshold", State.Configuration.TerminalThreshold.to_string()),
			("auto_expand_limit", State.Configuration.AutoExpandLimit.to_string()),
			("expected", Expected),
		],
	);

	// ── Fine-grained chain splitting: rewrite chained commands ──
	// Computed FIRST because backgrounding must see the command that will
	// actually run: with `poll_worker_all` on, the rewritten command is the one
	// that gets a handle, and the segment markers are what transform_tool_result
	// splits when the poll result comes back. LLMs chain
	// (`cd x && cargo build && cargo test`) into one call; rewriting with
	// segment markers lets the transform split the output into per-segment CCR
	// entries (N compact previews).
	// Tier 1 teaching loop: only chains with at least
	// `chain_split_min_segments` segments are rewritten - the
	// threshold adapts from retrieval consequences (invisible).
	let Command = Input
		.Parsed
		.get("args")
		.and_then(|Args| Args.get("command"))
		.and_then(|v| v.as_str());
	let Chain = match (State.ChainSplit.Enable, Tool) {
		(true, "terminal") => {
			Command.and_then(|Command| {
				aphrodite::Content::Split::Fn(Command)
					.filter(|Segments| Segments.len() >= State.ChainSplit.Minimum)
					.map(|Segments| (Segments.len(), aphrodite::Content::Marked::Command::Fn(&Segments)))
					.filter(|(_, Rewritten)| Rewritten != Command)
			})
		},
		_ => None,
	};

	// ── Auto-backgrounding: intercept BEFORE execution ──
	// Returns {"action":"modify","args":{"background":true,"notify_on_complete":true}}
	// so Hermes runs the tool in background instead of blocking. The predicate
	// sees the ORIGINAL command, not the split-rewritten one: its label is what
	// the model reads, and the rewritten command carries segment markers - the
	// mechanism's own vocabulary, which must never reach the transcript. The
	// decision is unchanged, because a split preserves the first segment, so a
	// prefix that matched the original still matches the rewrite.
	let Background = match (State.PollWorker.Enable, Tool) {
		(true, "terminal" | "process") => {
			// For `process(action='poll')`, don't background - it's a check call.
			let Poll = Tool == "process"
				&& Input
					.Parsed
					.get("args")
					.and_then(|Args| Args.get("action"))
					.and_then(|v| v.as_str())
					.map(|Action| Action == "poll")
					.unwrap_or(false);

			(!Poll)
				.then(|| aphrodite::Runtime::Poll::Should::Entry::Before::Fn(Command, State.PollWorker.All))
				.flatten()
				.map(|(_, Summary)| {
					// We don't create a BgTask here - Hermes handles the
					// process lifecycle. We'll track completion via
					// transform_tool_result when the agent polls.
					Summary
				})
		},
		_ => None,
	};

	// One `modify` carries both rewrites: each is a value resolved before the
	// decision to use one, and merging them is what keeps a chained command
	// split AND backgrounded rather than whichever branch is tested first.
	match (Chain, Background) {
		(None, None) => serde_json::Value::Null,
		(Chain, Background) => {
			let mut Args = Input.Parsed.get("args").cloned().unwrap_or_else(|| serde_json::json!({}));
			let mut Notes:Vec<String> = Vec::new();

			if let Some((Segments, Rewritten)) = Chain.as_ref() {
				Args["command"] = serde_json::Value::String(Rewritten.clone());
				Notes.push(format!("split chained command into {} segments (fine-grained CCR)", Segments));
			}
			if let Some(Summary) = Background.as_ref() {
				Args["background"] = serde_json::Value::Bool(true);
				Args["notify_on_complete"] = serde_json::Value::Bool(true);
				Notes.push(format!("auto-backgrounding `{}`", Summary));
			}

			serde_json::json!({
				"action": "modify",
				"args": Args,
				"message": format!("aphrodite: {}", Notes.join("; ")),
			})
		},
	}
}
