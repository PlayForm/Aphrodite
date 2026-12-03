# Source evidence and comparative research

Observed = inspected committed source; risk = plausible consequence not
reproduced; proposal = design to test. Upstream capabilities must be negotiated
per host version.

## 1. Hermes now exposes additional useful seams

**Deferred tool discovery.**
[tools/deferral.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/tools/deferral.py),
[tools/schemas.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/tools/schemas.py)
and
[tool search documentation](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/website/docs/user-guide/features/tool-search.md)
describe tool_search(queries,limit), tool_describe(names), tool_call(calls).
Core tools are normally eager, but a configured defer list can explicitly
include cold built-ins. This supersedes the earlier finding that core tools
never defer. The catalog offers descriptions, names-only, then server summaries
according to budget. BM25 and term coverage gates already exist in
[tool_search_catalog.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/tools/tool_search_catalog.py).
Search misses give available source hints; do not treat lexical miss as absence.
Native dispatch unwraps bridge calls and enforces real tool scope, schema
checks, hooks and approvals. Check exact batching support by version; docs
describe up to ten independent calls and host splitting, while deferral has a
local batch rejection helper. Do not implement a competing unsafe generic
registry dispatch. Native search bridge names are reserved. Built-in tool
visibility is not the same as grant availability.

**Frozen prompt and dynamic notes.**
[system_prompt.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/system_prompt.py#L119-L180)
freezes registered plugin prompt sections and restores them on resume. The
[registration API](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/hermes_cli/plugins_context.py#L839-L865)
provides bounded register_system_prompt_section. Use this for a tiny stable
orientation, not dynamic task instructions.
[prompt_refresh.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/prompt_refresh.py)
describes an explicit operator refresh epoch: next turn rebuilds prompt once,
retains history/session/tool pin, breaks cache once; no mid-turn file watcher.
[skills_index_delta.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/skills_index_delta.py)
delivers full difference against frozen skill index behind cached prefix only
when changed. This is a strong model for capability and procedure deltas.
[turn_context.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/turn_context.py)
composes pre_llm_call injection into user API content; replay sidecar preserves
the bytes for future requests. Do not equate this with a transient instruction
that disappears next call or with a system-role message. Examine per-inference
vs per-turn invocation in actual host. A model-triggered instruction activation
can be a tool result with trusted host provenance, then selected next inference
by the request adapter. Cannot assume old instruction text vanishes.

**Skills.**
[prompt_builder.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/prompt_builder.py#L1246-L1355)
demotes some categories to names-only but intentionally preserves every load
name. It has profile-aware root resolution and project/local/external
precedence.
[skills_tool.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/tools/skills_tool.py#L679-L755)
supports skill_view(name,file_path), checks disabled/platform state,
preprocesses skill body, and can ensure declared packages at load time. Loading
is not always pure text retrieval. Do not auto-open arbitrary skill based on
untrusted output or execute its inline shell preprocessing as part of indexing.
Preserve original skill safety, trust and native dedup. Use metadata-only scan
and approved inert procedure library first; avoid duplicating native skills
discovery for existing skills. Do not hide all names and expect a model to know
doors exist.

**Auxiliary preparation.**
[plugins_context.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/hermes_cli/plugins_context.py#L718-L739)
registers named auxiliary slots with defaults/inherit_from and operator
restrictions on core-task routing.
[plugin LLM access docs](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/website/docs/developer-guide/plugin-llm-access.md)
expose ctx.llm.complete, complete_structured and async variants, host-owned
auth, purpose and task identifiers, usage and route attribution, gated
provider/model overrides. Structured result.parsed may be None; schema
compliance is not evidence fidelity.
[auxiliary_task_config.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/auxiliary_task_config.py)
layers user config and enforces inheritance.
[auxiliary_structured_output.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/auxiliary_structured_output.py)
tracks model/endpoint rejection of response_format; no universal strict schema
guarantee. Use plugin LLM surface, not direct credential scraping or an
invisible secondary provider. No automatic paid call on every tool output.
Explicit budget, consent, data route and fallback; validate independent
extraction. Do not permit auxiliary suggestions to mutate system instructions,
execute tools or grant capability. Check whether a particular call path accounts
auxiliary usage in session totals; collect separately if needed.

**Prior contracts still apply.**
[context_engine.py](https://github.com/NousResearch/hermes-agent/blob/6bbc299e52dc418fdf1b8387546a9b6a693bc078/agent/context_engine.py#L137-L170)
provides request-local selection; preserve native compaction. Middleware and
tool overrides are scoped; earlier [EVIDENCE](../EVIDENCE.md) documents
audience, terminal redaction and storage risks. Revalidate relocated upstream
modules and adapter versions before implementation.

## 2. Current Aphrodite foundation

- [Flow Turn](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Context/Flow/Turn.rs):
  one gather/budget/join path, required sections survive budget, protected
  overflow reported. This is the owner for task-scoped context rather than a
  second assembler.
- [Collect](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Context/Flow/Turn/Collect.rs):
  first-turn orientation, directives, nudges, engine-offload required;
  retrieval/poll/ auto-expand/recall optional. All sections rendered before
  budget selection.
- [Budget](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Context/Flow/Turn/Budget.rs):
  longest fitting prefix of candidates, drops trailing optional sections only.
  Current budget measures bytes, not actual provider tokens.
- [Directive Build](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Context/Directive/Build.rs):
  renders full capped bodies of every active directive every time, in active
  order. Combined cap counts characters; truncation adds ellipsis. Directives
  are not yet versioned request-scoped procedure instances.
  [Swap](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Context/Directive/Verb/Swap.rs)
  replaces active set and latches manual turn; unknown name refused. Proposal:
  retain manual operator directive as higher-priority constraint, factor
  portable procedure cards from repeated active text, do not truncate safety
  constraints.
- [Catalog](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Session/Catalog.rs):
  marker/file counts use recent length and emitted watermarks; advances
  watermarks after building string. Collect calls Catalog before Budget can drop
  recall. **Risk:** omitted optional recall can advance watermark without model
  delivery; a fixed-size recent ring also makes length a poor sequence counter
  after saturation. Reproduce with tiny budget, eviction/replacement, retry,
  compaction. Propose monotonic generations and stage/commit at actual selected
  request; distinguish offered vs accepted vs resident. Do not assume a server
  accepted inference just because bytes assembled.
- [ToolResult Select](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Hook/ToolResult/Select.rs):
  empty, essential, own, threshold, live, compress. AutoExpand removes
  threshold/live gates and returns inline content from compress path. This
  conflicts with a strict demand-driven profile if unconditionally enabled. Keep
  old behavior as compatibility mode.
  [Apply](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite/Source/Hook/ToolResult/Apply.rs)
  executes plans without retesting policy; add new typed delivery modes here
  rather than parallel if ladders.
- [PreLLM bridge](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite-hermes/Source/Hook/Call/Dispatch/PreLLM.rs):
  dispatches single core flow assembler, records parent relation when provided.
  FFI input history byte length is not real model tokens; avoid serializing huge
  history to compute a routing hint. Extract trusted minimal context metadata in
  adapter.
- [Search](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite-hermes/Source/Tool/Register/Search.rs):
  preview/type substring, 20 results max, not body search. Add scoped search
  over structured stored evidence separately.
  [Retrieve](https://github.com/PlayForm/Aphrodite/blob/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad/crates/aphrodite-hermes/Source/Tool/Register/Retrieve.rs):
  recursive resolve before query narrowing, path route separate; can load too
  much before projection. Bound work before expansion and check
  authorization/read tracking. Existing session fallback and LRU durability
  issues remain gates (earlier dossier).

## 3. External evidence

- [Anthropic advanced tool use](https://www.anthropic.com/research/advanced-tool-use)
  (2025-11-24): deferred tools, programmatic calling and few-shot tool examples
  solve different bottlenecks. Reported internal 85% tool-context reduction in
  one setup, not a projected Aphrodite saving.
  [Programmatic tool calling](https://platform.claude.com/docs/en/agents-and-tools/tool-use/programmatic-tool-calling)
  reports average 11% performance improvement and 24% fewer input tokens on two
  search benchmarks. Workload-specific vendor results; do not extrapolate to
  coding agents.
- [Claude mid-conversation system/tool changes](https://platform.claude.com/docs/en/build-with-claude/mid-conversation-system-messages):
  provider-specific beta system messages, tool addition/removal and turn-scoped
  clear_at can preserve an earlier cache prefix; inline tool definitions have
  distinct beta headers/platform restrictions. Do not assume Hermes adapters
  pass these blocks, or other providers accept them. Probe provider/model/API
  mode and cache billing.
- [Cloudflare Code Mode](https://blog.cloudflare.com/code-mode-mcp/)
  (2026-02-20): search + execute behind a bounded sandbox gives broad API access
  with ~1000 tokens initial schema (author's implementation). Useful precedent
  for recipes and code-plane results.
  [Project Think](https://blog.cloudflare.com/project-think/) describes additive
  tiers of agent capabilities. Not proof that collapsing Hermes core tools
  improves success.
- [Agent Skills](https://github.com/agentskills/agentskills/blob/main/docs/home.mdx):
  metadata, instruction body and referenced resources form a progressive
  disclosure structure. Use existing skill conventions and explicit trust, not a
  second incompatible procedural ecosystem.
- [The Complexity Trap](https://arxiv.org/abs/2508.21433): compare simple
  historical observation masking to LLM summarization. Supports starting with
  deterministic masking; does not establish safety of suppressing first delivery
  or arbitrary tasks.
- Earlier DTOC/VISTA leads remain in
  [research continuation](../examples/RESEARCH-CONTINUATION.md); no numerical
  results reasserted here.

Source inspection only; no live reproduction, measured token savings, or release
claim.
