# Research execution plan and acceptance gates

Status: proposed. The active source renaming pass owns Rust changes. Do not
start implementation or add runtime rules until the migration is complete and a
fresh baseline is recorded.

## 1. Work packages

- R0 (P0) - pin host compatibility matrix; audit all capture boundaries,
  redaction, authority, session identity, native verification, plugin loader
  template parity. Produce source + live repro evidence. Investigate issue 53
  middleware header feasibility; no cross-provider leakage.
- R1 (P0) - audience and identity adapter. Probe local/remote kernels,
  direct/inline tools, worker context propagation, plugin reload, nested calls.
  Propose public upstream audience metadata and post-redaction capture seam if
  private APIs are inadequate.
- R2 (P0) - reference proof and lifecycle. Reuse existing storage; test scope,
  retention, crash, eviction, stale/expired references, recursive children,
  strict retrieval.
- R3 (P1) - Native+ delivery policy behind default-off feature flag; start
  terminal success receipts and search projection. Preserve essential file/skill
  bypass until residency semantics are established.
- R4 (P1) - request-local context selection; maintain native compaction and
  cache stability. Compare with deterministic historical masking alone; ensure
  durable transcript remains intact.
- R5 (P1) - use native execute_code with programmatic results preserved; expose
  bounded final observations and reference passing. Only then evaluate
  declarative graphs.
- R6 (P2) - source relations post-ARRT, schema tiers, optional minimal tool
  profiles.
- R7 (P2) - dependency-aware read reuse and adaptive policy; tune only after
  task-success parity and security gates. No default-on rollout without paired
  live trials.

Keep Python as host adapter, Rust as policy owner; update authoritative loader
template and submodule coherently only during implementation. Do not alter
generated ABI bindings manually. Respect branch/version/release ceremony and
existing boundary skills.

## 2. Required regression tests

| Area         | Negative and positive probes                                                                                        |
| ------------ | ------------------------------------------------------------------------------------------------------------------- |
| Audience     | local persistent, remote persistent, remote per-call, nested JSON indexing, programmatic terminal, final stdout     |
| Redaction    | synthetic sentinel in env dump, file, stderr, preview, log, archive, recursive retrieve; no real secret             |
| Outcome      | exit 0 with meaningful stdout, nonzero no-match, signal, timeout, cancellation, partial mutation, pending approval  |
| Verification | native verification evidence survives capture; failure hints remain actionable                                      |
| Scope        | two sessions and profiles, identical digest, different payload, missing IDs, concurrent nested tools, gateway child |
| Durability   | storage failure, crash before/after commit, LRU pressure, restart, nested refs, expiration, session deletion        |
| Protocol     | parallel groups, invalid tool calls, retry, provider-native reasoning, multimodal, empty replacement                |
| Dedup        | read -> ref -> reread, read -> mask -> reread, file change, compaction, programmatic read                           |
| Middleware   | continuation invoked once, exception before/after dispatch, no duplicate mutation, override unload restores         |
| Permissions  | disabled tools, unknown scope, path traversal, approval blocked, model-supplied scope spoof, stale schema           |
| Context      | cold/warm cache, long turn, manual compress, reset, smaller model, child clone, request-local selection             |
| Retrieval    | exact vs projected, bounded depth/bytes/tokens, cursor, cycles, marker literal, stale revision, no re-compression   |

Hard gates: zero duplicate mutations; zero false success on negative fixtures;
zero cross-scope disclosure; zero unrecoverable issued refs within promised
retention; no credential sentinel in Aphrodite-owned post-sanitization surfaces.
Preserve provider pairing and native authorization. Any failure disables
promotion, even if token savings are large.

## 3. Benchmark design

Extend existing
[methodology](../../../bench/conversational/BENCHMARK-METHODOLOGY.md), not a
parallel framework. Pin commit IDs, model/provider, context window, effort, task
fixture, seed if supported, environment, toolset, policy, storage state, cache
state. Use paired tasks with independent clean workspaces; randomized variant
order; repeat enough runs to report uncertainty. Distinguish deterministic
replay (mechanism ceiling) from live success (behavioral result). Do not select
only successful runs when reporting cost; report total spend divided by number
of successful tasks plus failure rate.

Variants: native Hermes, current Aphrodite, audience-only fix, Native+
projection, receipt/ref, historical masking, native execute_code, combined
fusion, relational schema, Code Mode schema. Isolate one factor at a time;
compare warm/cold cache separately. Use actual model token counters including
schema and system prompts, cached/uncached input, cache writes,
output/reasoning, retries, recall and auxiliary summarizer costs. Collect
p50/p95 wall latency, inference calls, actual tool executions, CPU/memory/IO,
reference miss/recall amplification, wrong tool calls, task success and effect
correctness.

Task families: compiler repair, multi-file refactor, repetitive reads/searches,
large structured API result, terminal output requested verbatim, sequential user
approval, interrupted mutation, long resumed conversation, nested code, multiple
concurrent profiles, multimodal, remote backend, MCP structured result, and
source-taxonomy discovery.

Provisional research target (not a release promise): at least 20% reduction in
total uncached-equivalent cost per successful task on output-heavy workloads,
with no meaningful degradation in task success; define a statistical
non-inferiority margin before trials (e.g. 2 percentage points, if sample size
supports it). Publish per-model and task-family outcomes, confidence intervals,
failures and negative results. Zero security/effect violations in regression
tests is mandatory regardless of benchmark variance.

## 4. Rollout and stop conditions

Default native behavior unchanged initially. Feature flags for audience, safe
receipt, projection, durable references, selection and schema profile
independently. Shadow mode calculates proposed delivery without changing
execution or model context; do not store raw sensitive data merely to evaluate a
policy. Shadow metrics do not establish agent behavior. Enable in isolated dev
profile only after fixtures pass. Rollback must preserve existing references and
native schemas; never re-run an action to recover lost output.

Stop if: unknown scope, post-redaction capture not provable, native verification
changed, programmatic result shape changed, reference recovery cannot be
guaranteed, native compaction displaced without fallback, or schema aliases
bypass authorization. If Hermes host lacks a needed public seam, propose
upstream contract or retain conservative native behavior; do not monkeypatch
security boundaries.

Before implementation, re-read current ARRT taxonomy and module resolution
skills. Use semantic relations and kind-named atomic exports in the completed
layout, not paths from the pinned historical evidence. No source moves, active
skill changes, version bumps, release or submodule pointer updates are part of
this dossier.
