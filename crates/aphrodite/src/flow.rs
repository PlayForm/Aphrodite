//! Flow-context assembler (report 05, P1) - the single choke point for ALL
//! per-turn injected context.
//!
//! Before this module, three separate call sites composed the model-visible
//! context independently: the Hermes bridge `pre_llm_call` arm, the
//! `context_engine_pre_llm` tool, and core `hooks::pre_llm_call`. The bridge
//! sites never called `build_directive_context`, so the directives system was
//! invisible on the only path real sessions use (bug class 01-F3 / 04-F1).
//!
//! `build_turn_context` assembles every section in a fixed order under one
//! hard byte cap (`state.flow_budget_chars`), dropping low-priority sections
//! from the BOTTOM when over budget. Every injection site now routes through
//! it, so the "bridge reimplements the hook body and forks" failure mode is
//! unrepresentable.

use crate::{
	marker::substitute_vars,
	state::{ActiveDirective, AphroditeState},
};

/// Compiled-in fallback prompt templates - the `[templates.prompts]` keys
/// (pre-Rust port of `_core/template.py` `_render_prompt_tmpl` fallbacks),
/// with the Rust-side current strings where those already ship compiled in
/// (`session_inject`, `search_hint`). A key absent from the TOML map falls
/// back to its entry here; an unknown key renders as "" (never panics).
pub const FALLBACK_PROMPTS:&[(&str, &str)] = &[
	("session_inject", SHIPPED_SESSION_INJECT),
	(
		"engine_offload",
		"These messages were offloaded to reduce context. Use aphrodite_retrieve({hash}) if needed. The {tail} \
		 messages below are your active context.",
	),
	(
		"auto_expand_guidance",
		"Tool outputs are auto-expanded - you see full content inline. If you see a CCR marker, retrieve only if the \
		 preview hints at useful content.",
	),
	(
		"catalog_context_warn",
		"context={ctx} msgs - prefer catalog over scanning history",
	),
	("search_hint", "Use aphrodite_retrieve(hash) to expand any entry."),
];

/// Render a `[templates.prompts]` template (pre-Rust port of
/// `_core/template.py` `_render_prompt_tmpl`).
///
/// Resolution: `templates.prompts[name]` → compiled-in fallback (see
/// [`FALLBACK_PROMPTS`]). `{var}` substitution applies to whichever string
/// won, with the same degrade-don't-panic semantics as the marker templates
/// (unknown placeholders stay verbatim). Consumers: `search_hint` feeds the
/// catalog hint; `session_inject` is resolved at config load;
/// `engine_offload` / `auto_expand_guidance` / `catalog_context_warn` are
/// available for the engine-offload / auto-expand / context-count sites.
pub fn render_prompt(state:&AphroditeState, name:&str, vars:&[(&str, &str)]) -> String {
	let tmpl = state
		.templates
		.as_ref()
		.and_then(|t| t.prompts.get(name))
		.map(String::as_str)
		.unwrap_or_else(|| fallback_prompt(name));
	substitute_vars(tmpl, vars)
}

fn fallback_prompt(name:&str) -> &'static str {
	FALLBACK_PROMPTS.iter().find(|(k, _)| *k == name).map(|(_, v)| *v).unwrap_or("")
}

/// Retrieval-guidance text for `retrieve_guidance = "standard"`.
const RETRIEVAL_GUIDANCE_STANDARD:&str = "CCR markers compress large tool output. Use aphrodite_retrieve(hash) when \
                                          the preview doesn't tell you enough; batch pending markers into one turn.";

/// Retrieval-guidance text for `retrieve_guidance = "verbose"`.
const RETRIEVAL_GUIDANCE_VERBOSE:&str = "CCR markers compress large tool output. Use aphrodite_retrieve(hash) when \
                                         the preview doesn't tell you enough; batch pending markers into one turn. \
                                         Prefer granular retrieval - pull the exact piece you need. Never re-read a \
                                         file you hold a marker for; never invent content you did not retrieve.";

/// Retrieval-guidance section (prompt knob `[prompts] retrieve_guidance`):
/// minimal (default) = current behavior, nothing extra; standard = one line;
/// verbose = extended. An unrecognized value warns and degrades to standard
/// rather than injecting nothing (warn + degrade house style; never panics).
fn retrieval_guidance_block(state:&AphroditeState) -> String {
	let text = match state.retrieve_guidance.as_str() {
		"minimal" | "" => return String::new(),
		"verbose" => RETRIEVAL_GUIDANCE_VERBOSE,
		other => {
			tracing::warn!(value = %other, "unknown retrieve_guidance value; degrading to standard");
			RETRIEVAL_GUIDANCE_STANDARD
		},
	};
	format!("[retrieval: {}]", text)
}

/// Auto-expand guidance section (prompt template `auto_expand_guidance`,
/// pre-Rust port): while `state.auto_expand` is enabled, inject the rendered
/// guidance so the model knows tool outputs arrive expanded inline (and that
/// a CCR marker appearing anyway is worth retrieving). Rendered through
/// [`render_prompt`] - a configured `[templates.prompts] auto_expand_guidance`
/// wins, the compiled-in fallback otherwise. Disabled (default) = no
/// guidance, current behavior; an unknown/empty template renders nothing.
fn auto_expand_guidance_block(state:&AphroditeState) -> String {
	if !state.auto_expand {
		return String::new();
	}
	let text = render_prompt(state, "auto_expand_guidance", &[]);
	if text.is_empty() {
		return String::new();
	}
	format!("[auto-expand: {}]", text)
}

/// Context-engine trigger + offload section (pre-Rust port of `_engine.py`
/// `compress`): while the context engine is enabled
/// (`state.context_engine_enabled`), ask it whether it archived middle
/// messages this turn ([`crate::session::engine_maybe_archive`]); when it
/// returns the rendered `engine_offload` prompt (marker + guidance), inject
/// it so the model sees the compacted history. Disabled, or enabled with the
/// engine returning `None` (nothing archived), = no injection, byte-identical
/// current behavior.
///
/// Mirrors `auto_expand_guidance_block` (gate on the state flag, section
/// injection through [`build_turn_context`]). Unlike the auto-expand line it
/// is counted in the always-survive tier when present: the archive already
/// mutated the conversation (session.rs owns that), so the explanation must
/// not be the first section dropped under budget pressure.
fn engine_offload_block(state:&mut AphroditeState) -> String {
	engine_offload_section_from(engine_archive_prompt(state))
}

/// Gate + trigger: call [`crate::session::engine_maybe_archive`] only while
/// the context engine is enabled. Disabled => the engine is never consulted
/// (this is the trigger's only call site) and nothing is injected.
fn engine_archive_prompt(state:&mut AphroditeState) -> Option<String> {
	if !state.context_engine_enabled {
		return None;
	}
	crate::session::engine_maybe_archive(state)
}

/// Wrap the engine's offload prompt into the injected section text; `None`
/// or an empty prompt injects nothing. Split out so the Some/None injection
/// semantics stay testable while `session::engine_maybe_archive` is still the
/// pre-landed stub (Task 3 implements the body).
fn engine_offload_section_from(prompt:Option<String>) -> String {
	match prompt {
		Some(text) if !text.is_empty() => format!("[engine-offload: {text}]"),
		_ => String::new(),
	}
}

/// Default first-turn session injection. Loaded from `[prompts] session_inject`
/// in aphrodite.toml; this constant is the fallback when the key is absent.
/// Rendered once (turn_counter == 0) by `build_first_turn_injection`, then
/// dropped. Empty string disables it entirely.
pub const SHIPPED_SESSION_INJECT:&str = "\
[APHRODITE] v{VERSION} active.
  This session is running with CCR compression. Tool outputs larger than a
  few hundred bytes are replaced with markers like <<<CCR:hash|type|size>>>.
  The marker is a handle to the content: aphrodite_retrieve(hash) returns
  the full original (sub-ms, local). Read the marker's type and size to
  decide whether the full content is needed; retrieve when your next action
  requires it, skip when the preview or type/size already answers. You can
  batch pending markers and retrieve selectively.
  Never re-read a file you already have a marker for. Use aphrodite_catalog
  to see stored entries, aphrodite_search to locate content by keyword, and
  aphrodite_prefetch for background file loads. Prefer granular retrieval
  over wholesale: pull the exact piece you need.
  Layer 2: per-turn catalog injected below each turn.
  Layer 3: load the aphrodite-tool-guide skill for full tool reference.";

/// Build the one-shot first-turn injection from the configured `session_inject`
/// template. Returns empty string if `state.session_inject` is empty or the
/// turn has advanced past 0 (first-turn only).
pub fn build_first_turn_injection(state:&AphroditeState) -> String {
	if state.session_inject.is_empty() || state.turn_counter > 0 {
		return String::new();
	}
	state.session_inject.replace("{VERSION}", env!("CARGO_PKG_VERSION"))
}

/// Build the active-directive context section, honouring
/// `[directives] inject_once`: when set, active directives render only at
/// conversation start (`turn_counter == 0`) instead of every turn.
pub fn active_directive_context(state:&AphroditeState) -> String {
	if state.directives_inject_once && state.turn_counter > 0 {
		return String::new();
	}
	crate::directives::build_directive_context(&state.directives, &state.active_directives)
}

/// Assemble the complete per-turn injected context, in fixed order, hard-capped
/// at `state.flow_budget_chars`.
///
/// Section order (top = highest survival priority; drop order is bottom-up:
/// the recall catalog goes first under budget pressure, directives + nudges
/// + the engine-offload prompt never drop):
///
/// ```text
/// [directives: focus] ...        (build_directive_context - never dropped)
/// [nudge: ...]                   (ephemeral one-shots, at most 2 - never dropped)
/// [engine-offload: ...]          (context-engine archive prompt - present only
///                                 when the engine archived this turn; never dropped)
/// [retrieval: ...]               (opt-in retrieve_guidance line - droppable)
/// [auto-expand: ...]             (opt-in auto_expand_guidance line - droppable)
/// [recall] <catalog summary>     (dropped first under budget pressure)
/// ```
///
/// `est_request_bytes` is reserved for the P9 telemetry line (chars/4 estimate)
/// and is accepted now so callers don't have to change signature later; T1
/// itself does not render a telemetry line.
pub fn build_turn_context(state:&mut AphroditeState, est_request_bytes:Option<usize>) -> String {
	let _ = est_request_bytes; // reserved for P9/T27 telemetry line
	// DEV-ONLY debug instrumentation (crate::debug): pre-turn timing
	// (captured only when the logger is on - one atomic load when off).
	let t0 = crate::debug::enabled().then(std::time::Instant::now);

	let budget = state.flow_budget_chars;

	// ── First-turn session injection (always-survive, top priority) ──
	let session_inject = build_first_turn_injection(state);

	// ── Always-survive sections (top priority) ──
	let directives = active_directive_context(state);
	let nudges = render_nudges(state);

	// ── Context-engine trigger + offload prompt (fires only when the engine
	// archived messages this turn; runs before the recall summary so any
	// engine state mutation lands before the catalog reads the markers) ──
	let engine_offload = engine_offload_block(state);
	let engine_offload_present = !engine_offload.is_empty();

	// ── Retrieval guidance (opt-in via [prompts] retrieve_guidance; drops
	// before bg status / recall under budget pressure) ──
	let retrieve = retrieval_guidance_block(state);

	// ── Auto-expand guidance (opt-in via state.auto_expand; drops before
	// bg status / recall under budget pressure) ──
	let auto_expand = auto_expand_guidance_block(state);

	// ── Droppable section: recall catalog, delta-only (04-F1) ──
	let recall = crate::session::catalog_summary(state);

	// ── Poll-worker status (above recall, dropped after recall) ──
	let bg_status = if state.poll_worker_enabled {
		crate::poll_worker::render_bg_task_status(state)
	} else {
		String::new()
	};

	// Assemble top-down, then drop from the bottom until within budget.
	let mut sections:Vec<String> = Vec::new();
	if !session_inject.is_empty() {
		sections.push(format!("[aphrodite: first-turn orientation]\n{}", session_inject.trim_end()));
	}
	if !directives.is_empty() {
		sections.push(directives.trim_end().to_string());
	}
	if !nudges.is_empty() {
		sections.push(nudges);
	}
	if engine_offload_present {
		sections.push(engine_offload);
	}
	if !retrieve.is_empty() {
		sections.push(retrieve);
	}
	if !bg_status.is_empty() {
		sections.push(bg_status);
	}
	if !auto_expand.is_empty() {
		sections.push(auto_expand);
	}
	// The recall block - RETRIEVE_HINT removed per 04-F2 (tool schemas
	// in the system prompt already teach retrieval; repeating it every
	// turn was 56 chars of pure noise, ~2.8k chars over 50 turns).
	if !recall.is_empty() {
		sections.push(format!("[recall]\n{}\n", recall.trim_end()));
	}
	// Count only PRESENT always-survive sections (fix 11: the old
	// `is_empty() as usize` casts were inverted - they counted ABSENT
	// sections, so a turn with an inject + directive + nudge present could
	// compute always_survive == 1 and drop directives/nudges under budget
	// pressure). Session inject non-empty, directives non-empty, nudges
	// present, engine-offload present; keep the min with the section count
	// so an empty turn never underflows the floor.
	let always_survive = (!session_inject.is_empty()) as usize
		+ (!directives.is_empty()) as usize
		+ nudges_present(state) as usize
		+ engine_offload_present as usize;
	let always_survive = always_survive.min(sections.len());
	while join_sections(&sections).len() > budget && sections.len() > always_survive {
		sections.pop();
	}

	let joined = join_sections(&sections);
	// DEV-ONLY debug instrumentation (crate::debug): pre-turn line with the
	// injected sections (label + byte size each), the flow budget, and the
	// cumulative metrics snapshot - emitted on every turn while the logger
	// is on.
	if let Some(t0) = t0 {
		let us = t0.elapsed().as_micros() as u64;
		crate::debug::add_timing(crate::debug::TimingCat::PreTurn, us);
		let secs:Vec<serde_json::Value> = sections
			.iter()
			.map(|s| serde_json::json!({"label": section_label(s), "bytes": s.len()}))
			.collect();
		crate::debug::log_at(
			state.debug_level,
			"pre_turn_sections",
			&[
				("turn", state.turn_counter.to_string()),
				("budget", budget.to_string()),
				("always_survive", always_survive.to_string()),
				("sections", serde_json::to_string(&secs).unwrap_or_default()),
				("pending_markers", state.recent_markers.len().to_string()),
				("metrics", crate::debug::metrics_json().to_string()),
				("elapsed_us", us.to_string()),
			],
		);
	}
	joined
}

/// DEV-ONLY: short label for an injected section, derived from its first
/// line (the section order is fixed by [`build_turn_context`]).
fn section_label(s:&str) -> &'static str {
	if s.starts_with("[directives") {
		"directives"
	} else if s.starts_with("[nudge") {
		"nudges"
	} else if s.starts_with("[engine-offload") {
		"engine_offload"
	} else if s.starts_with("[retrieval") {
		"retrieval"
	} else if s.starts_with("[auto-expand") {
		"auto_expand"
	} else if s.starts_with("[recall]") {
		"recall"
	} else if s.starts_with("[aphrodite: first-turn") {
		"session_inject"
	} else {
		"other"
	}
}

/// Number of leading "never-drop" sections currently present (directives +
/// nudge block). Used to compute the floor for bottom-up dropping.
fn nudges_present(state:&AphroditeState) -> bool {
	state
		.ephemeral_directives
		.iter()
		.any(|e| e.inline.is_some() && e.expires_after_turn.is_none_or(|exp| exp >= state.turn_counter))
}

fn join_sections(sections:&[String]) -> String { sections.join("\n") }

/// Render at most 2 active inline nudges as `[nudge: <text>]` lines, newest
/// wins (P3/T9). An entry renders while it has not expired
/// (`expires_after_turn >= turn_counter`, or `None` = permanent).
pub fn render_nudges(state:&AphroditeState) -> String {
	let mut lines:Vec<String> = state
		.ephemeral_directives
		.iter()
		.rev() // newest first
		.filter(|e| e.inline.is_some())
		.filter(|e| e.expires_after_turn.is_none_or(|exp| exp >= state.turn_counter))
		.take(2)
		.filter_map(|e| e.inline.as_ref().map(|t| format!("[nudge: {t}]")))
		.collect();
	// Preserve newest-last visual order (we collected newest-first).
	lines.reverse();
	lines.join("\n")
}

/// Push an inline nudge that renders on the next `pre_llm_call` and self-purges
/// after `ttl_turns` (P3/T9). `ttl_turns = 1` is a one-shot: rendered on the
/// next turn, purged at the following `post_llm_call`. At most 4 ephemeral
/// entries are stored; pushing a 5th drops the oldest.
pub fn push_nudge(state:&mut AphroditeState, text:&str, ttl_turns:usize) {
	let expires = Some(state.turn_counter + ttl_turns);
	state.ephemeral_directives.push(ActiveDirective {
		name:String::new(),
		inline:Some(text.to_string()),
		expires_after_turn:expires,
	});
	while state.ephemeral_directives.len() > 4 {
		// Evict the oldest (front). `drain(..1)` was chosen over a VecDeque
		// type change to keep the field type stable for consumers (fix 12).
		state.ephemeral_directives.drain(..1);
	}
}

/// Purge expired ephemeral directives (P3/T9). Called from `post_llm_call`
/// AFTER `next_turn` advances the counter, so a nudge pushed during turn N
/// (expiring at N + ttl) renders in turn N+1's context exactly once for ttl=1.
pub fn purge_expired_nudges(state:&mut AphroditeState) {
	let counter = state.turn_counter;
	state
		.ephemeral_directives
		.retain(|e| e.expires_after_turn.is_none_or(|exp| exp >= counter));
}

// ── Turn-telemetry helpers (P2) ────────────────────────────

/// FNV-1a offset basis / prime (64-bit).
const FNV_OFFSET:u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME:u64 = 0x0000_0100_0000_01B3;

fn fnv1a(bytes:&[u8]) -> u64 {
	let mut hash = FNV_OFFSET;
	for &b in bytes {
		hash ^= b as u64;
		hash = hash.wrapping_mul(FNV_PRIME);
	}
	hash
}

/// Keys whose values are volatile noise (change run-to-run for the same logical
/// call) - stripped before hashing so the same command twice yields the same
/// signature (P2/T7).
const VOLATILE_KEYS:&[&str] = &["timeout", "timestamp", "session_id", "tool_call_id"];

/// FNV-1a signature of `tool` + normalized args (P2/P8 similarity key).
///
/// Args are normalized by serializing the object with keys sorted and volatile
/// keys stripped, so the same logical call hashes stably; a different file path
/// yields a different signature. Terminal calls (args carrying a `command`
/// string) normalize to the trimmed command string.
pub fn normalize_args_sig(tool:&str, args:Option<&serde_json::Value>) -> u64 {
	let mut buf = String::new();
	buf.push_str(tool);
	buf.push('\u{1}');
	if let Some(v) = args {
		// Terminal-style calls: the command string is the whole identity.
		if let Some(cmd) = v.get("command").and_then(|c| c.as_str()) {
			buf.push_str(cmd.trim_end());
		} else if let Some(obj) = v.as_object() {
			let mut keys:Vec<&String> = obj.keys().filter(|k| !VOLATILE_KEYS.contains(&k.as_str())).collect();
			keys.sort();
			for k in keys {
				buf.push_str(k);
				buf.push('=');
				// Compact, stable string form of the value.
				buf.push_str(&obj[k].to_string());
				buf.push('\u{1f}');
			}
		} else {
			buf.push_str(&v.to_string());
		}
	}
	fnv1a(buf.as_bytes())
}

/// FNV-1a signature of an error: `error_type` + first line of `error_message`
/// (P2/P7). Distinct compiler errors differ on line 1, so this stays
/// discriminating without over-matching.
pub fn error_sig(error_type:Option<&str>, error_message:Option<&str>) -> u64 {
	let mut buf = String::new();
	buf.push_str(error_type.unwrap_or(""));
	buf.push('\u{1}');
	if let Some(msg) = error_message {
		buf.push_str(msg.lines().next().unwrap_or("").trim());
	}
	fnv1a(buf.as_bytes())
}

/// Cheap aggregate over the last `n` turns of `tool_events` (P2/T7). Scans
/// events with `turn > turn_counter - n`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowStats {
	pub reads:usize,
	pub writes:usize,
	pub searches:usize,
	pub errors:usize,
	pub distinct_error_sigs:usize,
	pub new_files:usize,
	pub total_calls:usize,
}

/// Compute `WindowStats` over the last `n` turns (P2/T7).
pub fn turn_window(state:&AphroditeState, n:usize) -> WindowStats {
	let floor = state.turn_counter.saturating_sub(n);
	let mut stats = WindowStats::default();
	let mut error_sigs = std::collections::HashSet::new();
	let mut seen_paths = std::collections::HashSet::new();
	for ev in state.tool_events.iter().filter(|e| e.turn > floor) {
		stats.total_calls += 1;
		if !ev.ok {
			stats.errors += 1;
			if let Some(sig) = ev.error_sig {
				error_sigs.insert(sig);
			}
		}
		if let Some(path) = &ev.wrote_path {
			stats.writes += 1;
			if seen_paths.insert(path.clone()) {
				stats.new_files += 1;
			}
		} else {
			match ev.tool.as_str() {
				"read_file" => stats.reads += 1,
				"search_files" => stats.searches += 1,
				_ => {},
			}
		}
	}
	stats.distinct_error_sigs = error_sigs.len();
	stats
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::{
		directives::Directive,
		state::{MarkerEntry, ToolEvent},
	};

	fn state_with_directive(name:&str, body:&str) -> AphroditeState {
		let mut s = AphroditeState::default();
		s.directives
			.insert(name.into(), Directive { name:name.into(), content:body.into() });
		s.active_directives = vec![name.into()];
		s
	}

	fn add_marker(s:&mut AphroditeState, hash:&str, turn:usize) {
		s.record_marker(MarkerEntry {
			hash:hash.into(),
			ccr_type:"text".into(),
			size:100,
			preview:"[text] some preview content here".into(),
			turn,
			center:None,
			meta:None,
		});
	}

	// ── T1: the assembler drops the recall catalog before directives when the
	// budget is too small - directives are never dropped. ──
	#[test]
	fn test_budget_drops_catalog_before_directives() {
		let mut s = state_with_directive("focus", "stay targeted, minimal tool usage");
		// 50 markers so the catalog_summary is large.
		for i in 0..50 {
			add_marker(&mut s, &format!("hash{i:040}"), i);
		}
		// Budget large enough for the directive block but too small for the
		// recall block to also fit, so the catalog must be dropped first.
		s.flow_budget_chars = 90;
		let ctx = build_turn_context(&mut s, None);
		assert!(ctx.contains("[directives:"), "directives must survive: {ctx}");
		assert!(
			!ctx.contains("[recall]"),
			"catalog must be dropped first under budget pressure: {ctx}"
		);
	}

	// ── Fix 11 regression: turn zero with all three always-survive sections
	// (session inject + directive + nudge) plus many markers must drop the
	// recall catalog while keeping all three alive. The old inverted
	// always_survive (== 1 here) would have dropped the nudge and directive
	// too. ──
	#[test]
	fn test_budget_keeps_all_always_survive_sections_on_turn_zero() {
		let mut s = state_with_directive("focus", "stay targeted, minimal tool usage");
		s.session_inject = SHIPPED_SESSION_INJECT.to_string();
		s.turn_counter = 0;
		push_nudge(&mut s, "check marker sizes before retrieving", 1);
		// 50 markers so the recall catalog is large and must drop.
		for i in 0..50 {
			add_marker(&mut s, &format!("hash{i:040}"), i);
		}
		// Budget well below the three always-survive sections combined, so
		// only the recall catalog may drop.
		s.flow_budget_chars = 600;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[aphrodite: first-turn orientation]"),
			"session inject must survive: {ctx}"
		);
		assert!(ctx.contains("[directives:"), "directives must survive: {ctx}");
		assert!(ctx.contains("[nudge:"), "nudge must survive: {ctx}");
		assert!(!ctx.contains("[recall]"), "catalog must be the only section dropped: {ctx}");
	}

	// ── T2: the retrieve-hint boilerplate is no longer emitted per turn
	// (04-F2 fix). Tool schemas in the system prompt already teach retrieval. ──
	#[test]
	fn test_retrieve_hint_not_in_per_turn_context() {
		let mut s = AphroditeState::default();
		add_marker(&mut s, &"a".repeat(40), 0);
		s.flow_budget_chars = 4000;
		let ctx = build_turn_context(&mut s, None);
		assert_eq!(
			ctx.matches("retrieve: aphrodite_retrieve").count(),
			0,
			"retrieve hint must NOT appear in per-turn context (04-F2): {ctx}"
		);
	}

	#[test]
	fn test_empty_state_yields_empty_context() {
		let mut s = AphroditeState::default();
		assert_eq!(build_turn_context(&mut s, None), "");
	}

	#[test]
	fn test_normalize_args_sig_stable_across_volatile_keys() {
		let a = serde_json::json!({"path": "src/x.rs", "timeout": 30, "session_id": "abc"});
		let b = serde_json::json!({"path": "src/x.rs", "timeout": 99, "session_id": "zzz"});
		assert_eq!(
			normalize_args_sig("read_file", Some(&a)),
			normalize_args_sig("read_file", Some(&b)),
			"volatile keys must not affect the signature"
		);
		// A different file path yields a different signature.
		let c = serde_json::json!({"path": "src/y.rs"});
		assert_ne!(
			normalize_args_sig("read_file", Some(&a)),
			normalize_args_sig("read_file", Some(&c))
		);
		// Same command twice => same sig (terminal path).
		let cmd1 = serde_json::json!({"command": "cargo test   "});
		let cmd2 = serde_json::json!({"command": "cargo test"});
		assert_eq!(
			normalize_args_sig("terminal", Some(&cmd1)),
			normalize_args_sig("terminal", Some(&cmd2))
		);
	}

	#[test]
	fn test_turn_window_counts_reads_writes_errors() {
		let mut s = AphroditeState::default();
		s.turn_counter = 10;
		s.record_tool_event(ToolEvent {
			turn:10,
			tool:"read_file".into(),
			sig:1,
			ok:true,
			error_sig:None,
			bytes:100,
			wrote_path:None,
		});
		s.record_tool_event(ToolEvent {
			turn:10,
			tool:"write_file".into(),
			sig:2,
			ok:true,
			error_sig:None,
			bytes:50,
			wrote_path:Some("src/a.rs".into()),
		});
		s.record_tool_event(ToolEvent {
			turn:9,
			tool:"terminal".into(),
			sig:3,
			ok:false,
			error_sig:Some(42),
			bytes:20,
			wrote_path:None,
		});
		// old event outside the window
		s.record_tool_event(ToolEvent {
			turn:2,
			tool:"read_file".into(),
			sig:4,
			ok:true,
			error_sig:None,
			bytes:0,
			wrote_path:None,
		});
		let w = turn_window(&s, 5);
		assert_eq!(w.reads, 1);
		assert_eq!(w.writes, 1);
		assert_eq!(w.new_files, 1);
		assert_eq!(w.errors, 1);
		assert_eq!(w.distinct_error_sigs, 1);
		assert_eq!(w.total_calls, 3, "the turn-2 event is outside the 5-turn window");
	}

	#[test]
	fn test_build_turn_context_omits_poll_status_when_disabled() {
		let mut s = AphroditeState::default();
		s.poll_worker_enabled = false;
		s.turn_counter = 5;
		crate::poll_worker::insert_bg_task(&mut s, "t1".into(), "terminal".into(), "cargo build".into(), 1);
		let ctx = build_turn_context(&mut s, None);
		assert!(
			!ctx.contains("[poll workers]"),
			"disabled flag must omit poll worker status: {ctx}"
		);
	}

	#[test]
	fn test_build_turn_context_includes_poll_status_when_enabled() {
		let mut s = AphroditeState::default();
		s.poll_worker_enabled = true;
		s.turn_counter = 5;
		crate::poll_worker::insert_bg_task(&mut s, "t1".into(), "terminal".into(), "cargo build".into(), 1);
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[poll workers]"),
			"enabled flag must include poll worker status: {ctx}"
		);
	}

	// ── First-turn session injection: rendered only on turn 0, dropped after ──
	#[test]
	fn test_first_turn_injection_renders_on_turn_zero() {
		let mut s = AphroditeState::default();
		s.session_inject = SHIPPED_SESSION_INJECT.to_string();
		s.turn_counter = 0;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[aphrodite: first-turn orientation]"),
			"session inject must appear on turn 0: {ctx}"
		);
		assert!(
			ctx.contains("<<<CCR:hash|type|size>>>"),
			"session inject must contain CCR marker example: {ctx}"
		);
	}

	#[test]
	fn test_first_turn_injection_suppressed_after_turn_zero() {
		let mut s = AphroditeState::default();
		s.session_inject = SHIPPED_SESSION_INJECT.to_string();
		s.turn_counter = 1;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			!ctx.contains("[aphrodite: first-turn orientation]"),
			"session inject must NOT appear after turn 0: {ctx}"
		);
	}

	#[test]
	fn test_first_turn_injection_disabled_when_empty() {
		let mut s = AphroditeState::default();
		s.session_inject = String::new();
		s.turn_counter = 0;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			!ctx.contains("[aphrodite: first-turn orientation]"),
			"empty session_inject must produce no injection: {ctx}"
		);
	}

	#[test]
	fn test_first_turn_injection_replaces_version_placeholder() {
		let mut s = AphroditeState::default();
		s.session_inject = "aphrodite v{VERSION} ready".to_string();
		s.turn_counter = 0;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains(&format!("aphrodite v{}", env!("CARGO_PKG_VERSION"))),
			"{{VERSION}} must be replaced: {ctx}"
		);
		assert!(!ctx.contains("{VERSION}"), "unreplaced {{VERSION}} placeholder: {ctx}");
	}

	// ── [directives] inject_once: rendered at turn 0, suppressed after ──
	#[test]
	fn test_directives_inject_once_renders_on_turn_zero_only() {
		let mut s = state_with_directive("focus", "stay targeted");
		s.directives_inject_once = true;
		s.turn_counter = 0;
		let ctx0 = build_turn_context(&mut s, None);
		assert!(ctx0.contains("[directives: focus]"), "turn 0 must include directives: {ctx0}");
		s.turn_counter = 1;
		let ctx1 = build_turn_context(&mut s, None);
		assert!(!ctx1.contains("[directives:"), "turn 1 must suppress directives: {ctx1}");
	}

	#[test]
	fn test_directives_default_repeat_every_turn() {
		let mut s = state_with_directive("focus", "stay targeted");
		s.turn_counter = 1;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[directives: focus]"),
			"default repeats directives every turn: {ctx}"
		);
	}

	// ── [templates.prompts] rendering (pre-Rust port of
	// `_core/template.py` `_render_prompt_tmpl`) ──

	fn state_with_prompt(name:&str, tmpl:&str) -> AphroditeState {
		let mut s = AphroditeState::default();
		s.templates = Some(crate::state::TemplatesConfig::default());
		s.templates.as_mut().unwrap().prompts.insert(name.into(), tmpl.into());
		s
	}

	#[test]
	fn test_render_prompt_from_templates_map() {
		let s = state_with_prompt("engine_offload", "offloaded {hash} keep {tail}");
		assert_eq!(
			render_prompt(&s, "engine_offload", &[("hash", "abc123"), ("tail", "5")]),
			"offloaded abc123 keep 5"
		);
	}

	#[test]
	fn test_render_prompt_configured_template_wins_over_fallback() {
		let mut s = AphroditeState::default();
		s.templates = Some(crate::state::TemplatesConfig::default());
		s.templates
			.as_mut()
			.unwrap()
			.prompts
			.insert("search_hint".into(), "custom {hash} hint".into());
		assert_eq!(render_prompt(&s, "search_hint", &[("hash", "xyz")]), "custom xyz hint");
	}

	#[test]
	fn test_render_prompt_fallback_when_key_absent() {
		let s = AphroditeState::default(); // templates = None
		assert_eq!(
			render_prompt(&s, "engine_offload", &[("hash", "h1"), ("tail", "3")]),
			"These messages were offloaded to reduce context. Use aphrodite_retrieve(h1) if needed. The 3 messages \
			 below are your active context."
		);
		assert_eq!(
			render_prompt(&s, "catalog_context_warn", &[("ctx", "120")]),
			"context=120 msgs - prefer catalog over scanning history"
		);
		assert_eq!(
			render_prompt(&s, "search_hint", &[]),
			"Use aphrodite_retrieve(hash) to expand any entry."
		);
		assert_eq!(
			render_prompt(&s, "auto_expand_guidance", &[]),
			"Tool outputs are auto-expanded - you see full content inline. If you see a CCR marker, retrieve only if \
			 the preview hints at useful content."
		);
		// The session_inject fallback is the shipped constant; {VERSION} is
		// an unknown var here and stays verbatim, so the output is identical.
		assert_eq!(render_prompt(&s, "session_inject", &[]), SHIPPED_SESSION_INJECT);
		// Unknown key => empty string, no panic.
		assert_eq!(render_prompt(&s, "no_such_key", &[]), "");
	}

	#[test]
	fn test_render_prompt_unknown_var_left_verbatim() {
		let s = state_with_prompt("catalog_context_warn", "ctx={ctx} typo={typo}");
		assert_eq!(render_prompt(&s, "catalog_context_warn", &[("ctx", "9")]), "ctx=9 typo={typo}");
	}

	// ── retrieve_guidance knob: minimal (default) injects nothing, standard
	// and verbose inject progressively more into the per-turn flow ──

	#[test]
	fn test_retrieve_guidance_minimal_injects_nothing() {
		let mut s = AphroditeState::default();
		s.retrieve_guidance = "minimal".into();
		s.turn_counter = 5;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			!ctx.contains("[retrieval:"),
			"minimal must not inject retrieval guidance: {ctx}"
		);
	}

	#[test]
	fn test_retrieve_guidance_default_injects_nothing() {
		let mut s = AphroditeState::default();
		s.turn_counter = 5;
		let ctx = build_turn_context(&mut s, None);
		assert!(!ctx.contains("[retrieval:"), "absent knob (default) must not inject: {ctx}");
	}

	#[test]
	fn test_retrieve_guidance_standard_injects_line() {
		let mut s = AphroditeState::default();
		s.retrieve_guidance = "standard".into();
		s.turn_counter = 5;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[retrieval: CCR markers compress large tool output."),
			"standard must inject one guidance line: {ctx}"
		);
		assert!(!ctx.contains("Never re-read"), "standard must stay single-line: {ctx}");
	}

	#[test]
	fn test_retrieve_guidance_verbose_injects_extended() {
		let mut s = AphroditeState::default();
		s.retrieve_guidance = "verbose".into();
		s.turn_counter = 5;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[retrieval:") && ctx.contains("Never re-read a file"),
			"verbose must inject the extended guidance: {ctx}"
		);
	}

	#[test]
	fn test_retrieve_guidance_unknown_value_degrades_to_standard() {
		let mut s = AphroditeState::default();
		s.retrieve_guidance = "bogus".into();
		s.turn_counter = 5;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[retrieval: CCR markers compress large tool output."),
			"unknown value must warn + degrade to standard: {ctx}"
		);
	}

	// ── Auto-expand guidance: injected only while state.auto_expand is on
	// (rendered via render_prompt with the compiled-in fallback); absent by
	// default (current behavior). ──

	#[test]
	fn test_auto_expand_guidance_injected_when_enabled() {
		let mut s = AphroditeState::default();
		s.auto_expand = true;
		s.turn_counter = 5;
		s.flow_budget_chars = 4000;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[auto-expand:") && ctx.contains("Tool outputs are auto-expanded"),
			"auto-expand guidance must be injected when enabled: {ctx}"
		);
	}

	#[test]
	fn test_auto_expand_guidance_absent_when_disabled() {
		let mut s = AphroditeState::default(); // auto_expand = false
		s.turn_counter = 5;
		s.flow_budget_chars = 4000;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			!ctx.contains("[auto-expand:") && !ctx.contains("auto-expanded"),
			"absent auto-expand must inject no guidance: {ctx}"
		);
	}

	#[test]
	fn test_auto_expand_guidance_uses_configured_template() {
		let mut s = state_with_prompt("auto_expand_guidance", "inline {limit} limit");
		s.auto_expand = true;
		s.turn_counter = 5;
		s.flow_budget_chars = 4000;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			ctx.contains("[auto-expand: inline {limit} limit]"),
			"configured template must win over the fallback: {ctx}"
		);
	}

	// ── Context-engine trigger + offload injection (pre-Rust port): while
	// `state.context_engine_enabled` is set, `engine_archive_prompt` consults
	// `session::engine_maybe_archive` (the trigger's single call site) and the
	// returned prompt is injected as a `[engine-offload: ...]` section; disabled
	// or engine returning None = nothing, byte-identical current behavior. The
	// engine body is still the pre-landed stub (always None), so the Some-path
	// injection semantics are exercised on `engine_offload_section_from`. ──

	#[test]
	fn test_engine_offload_disabled_no_call_no_injection() {
		// Disabled: the gate short-circuits inside `engine_archive_prompt`
		// BEFORE `session::engine_maybe_archive` (its only call site), so the
		// engine is never consulted and no section can appear.
		let mut s = AphroditeState::default();
		s.context_engine_enabled = false;
		s.turn_counter = 5;
		s.flow_budget_chars = 4000;
		let ctx = build_turn_context(&mut s, None);
		assert!(!ctx.contains("[engine-offload"), "disabled engine must inject nothing: {ctx}");
		assert_eq!(engine_archive_prompt(&mut s), None, "gate must yield None while disabled");
	}

	#[test]
	fn test_engine_offload_prompt_injected_when_engine_returns_some() {
		// Engine returned a prompt => the wrapped section is what the model sees.
		// The full build_turn_context path cannot produce Some yet: the
		// `session::engine_maybe_archive` stub returns None until Task 3 lands.
		let section = engine_offload_section_from(Some("offloaded abc123 keep 5".to_string()));
		assert_eq!(section, "[engine-offload: offloaded abc123 keep 5]");
		// An empty prompt degrades to no injection, never a bare section.
		assert_eq!(engine_offload_section_from(Some(String::new())), "");
	}

	#[test]
	fn test_engine_offload_nothing_injected_when_engine_returns_none() {
		// Engine enabled (default) + stub returning None => no injection.
		let mut s = AphroditeState::default();
		assert_eq!(engine_offload_section_from(engine_archive_prompt(&mut s)), "");
		assert_eq!(engine_offload_section_from(None), "");
	}

	#[test]
	fn test_engine_offload_default_state_unchanged() {
		// Default state: engine enabled (default) but the pre-landed
		// `engine_maybe_archive` stub returns None => no archive, no injection -
		// byte-identical current behavior (and the context stays empty).
		let mut s = AphroditeState::default();
		s.turn_counter = 5;
		s.flow_budget_chars = 4000;
		let ctx = build_turn_context(&mut s, None);
		assert!(
			!ctx.contains("[engine-offload"),
			"stub engine (None) must inject nothing: {ctx}"
		);
		assert_eq!(ctx, "", "default state must produce the same empty context as before");
	}
}
