# Discrepancy log - PAIR-6-A (docs/examples/), 2026-09-19

Append-only. Format: `- [date] file: claim X stale; source says Y (file:line)`.
Scope: docs/examples/llm-view.md rewritten against .hermes/examples/ captures
and source.

- [2026-09-19] docs/examples/llm-view.md: cross-references used
  `tree/Development` links; correct per the per-file branch rule - the file
  lives on the Development working line, so `tree/Development` matches the
  branch it lives on.
- [2026-09-19] docs/examples/llm-view.md: compressed example labeled "v1.3.2";
  binary is 1.4.6 (plugin.yaml, BINARY_VERSION, both Cargo.toml).
- [2026-09-19] docs/examples/llm-view.md: Scenario 1 marker metadata
  `[code_rust: lang=rs;fns=main,run_single,proxy_handler;structs=AppState,Secret;impls=AppState;traits=CcrStore;ln=414]` -
  fabricated format; real code preview is
  `[code:9fns fn new(cap:usize) -> Arc<Self> 112L]`
  (previews/model_family-code_first.md P03, compression/code_multiplier-3.0.md
  C18; source_code type, code_first template
  `[{type}:{fns}fns ... {sigs} {ln}L]`).
- [2026-09-19] docs/examples/llm-view.md: conversation flow claimed
  `threshold_for(code_rust) → 4KB (×4)`; default `code_multiplier` is 3.0,
  scaling tool_threshold_token 512 to 1536 bytes for code types
  (compression/code_multiplier-3.0.md C18).
- [2026-09-19] docs/examples/llm-view.md: Scenario 2 compressed format
  `[error: trace=...;msg=...;N_errors=1]` - fabricated; real build_error preview
  is `[build:2E 0W 11L | error[E0308]: mismatched types]`
  (templates/build_error-preview-code_first.md; rustc E0308, 801 bytes,
  build-family format).
- [2026-09-19] docs/examples/llm-view.md: Scenario 3 "hint" mechanism
  (`_ccr_hint`, `parse_and_push`, HintContext, DEBUG/REVIEW session modes) -
  does not exist in v1.4.6 source (grep `_ccr_hint`/`parse_and_push` in
  crates/ + plugins/ = 0 hits); M11 finding: `templates.marker.hint` string is
  never relayed (templates/marker-format-default.md). Replaced by the real
  session-orientation mechanism: `directives.active`
  (directives/active-focus-foresight.md, active-explore.md, active-empty.md).
- [2026-09-19] docs/examples/llm-view.md: Scenario 4 "hint=code_rust/debug"
  multi-turn flow - same fabricated hint mechanics; replaced with the real
  multi-turn marker/retrieve/auto_expand flow
  (prompts/retrieve_guidance-minimal.md M01 verbatim AphroditeRetrieve call;
  auto_expand-true.md / auto_expand-false.md C11/C12).
- [2026-09-19] docs/examples/llm-view.md: Scenario 5 claimed "proxy.rs 1989
  lines / 67,097 bytes" and "all 1989 lines"; real file is 3838 lines / 142,519
  bytes (`wc -c -l crates/aphrodite/src/proxy.rs`).
- [2026-09-19] docs/examples/llm-view.md: Scenario 5 partial-expansion marker
  `[code_rust: lang=rs;fns=build_state,...]` - fabricated format (same as
  Scenario 1 entry); retrieval restores full content, there is no
  "structure"-hint partial expansion in 1.4.6.
- [2026-09-19] docs/examples/llm-view.md: Token Economics table rows (proxy.rs
  67,097; JSON 8,234; git diff 4,521; debug hint 67,097) - no such captured
  payloads; replaced with real captured sizes: ls 5,889, source_code 2,645,
  build_error 801, json 1,728, diff 987 (compression/engine_threshold_pct-45.md
  C01, previews/model_family-code_first.md P03,
  templates/*-preview-code_first.md).
- [2026-09-19] docs/examples/llm-view.md: Scenario 1 "The LLM reads: Line 1 -
  actual code preview (first 3 lines)" - token-mode relayed result carries the
  marker plus ONE structure-map preview line, no raw code excerpt
  (previews/model_family-code_first.md P03; raw excerpts are a cache-mode
  behavior, not token mode).
