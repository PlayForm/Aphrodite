# Incremental implementation and empirical acceptance

Use the [Rust harness development line](../../bench/rust-harness/INDEX.md) for
controlled evaluation; do not mix benchmark implementation with runtime
experiments. Existing programmatic tests are correctness gates, not benchmarks.
No paid calls in this note.

## 1. Sequence

D0: revalidate latest Hermes API/loader/ARRT owner paths. Resolve prior P0
audience, redaction, reference proof, scope, native read-tracking, compaction
and tool pairing. D1: native deferred tool inventory, pin bootstrap,
deterministic generic door library. No full overrides or secondary model.
Measure discovery miss/extra inference cost. D2: verified receipt and typed
projection for narrow known terminal/search cases; strict no-auto-expand profile
default off, fallback native; preserve essential bypass. D3: scoped bounded
query/index over CCR, query before expansion, durable references. D4:
stage/commit catalog generations, request-scoped procedure activation/delta,
retirement, cache-stable request selection; retain native compaction. D5: named
deterministic recipes using host authority; compare execute_code. D6: optional
offline generated library after review, provider-specific renderers. D7: opt-in
auxiliary ranker then extractor with verified output and accounted costs. D8:
broader eligible tool families, minimal schema profiles/provider-native dynamic
messages, adaptive calibrated policy. No promotion without measured parity.
Every phase independently disableable, no data/protocol breaking migration or
lost refs. Default-on change requires explicit promotion.

## 2. Hard correctness fixtures

- All emitted tool calls have paired result; parallel/invalid/deferred/inline
  calls.
- Programmatic nested results unchanged, synchronous behavior preserved.
- Success receipt never hides failure, partial mutation, pending
  process/approval, verification warning or user-requested output; no duplicated
  side effect.
- Redaction canary absent from store, preview, log, auxiliary input and
  response.
- Wrong scope/profile/ref, stale revision, evicted/expired blob, nested marker
  cycle, path escape, disabled/deferred tool grant, malicious tool text
  masquerading as card.
- Exact retrieval and projections faithful, cursor revision fixed; unknown index
  != absence.
- Native read dedup/compaction semantics; masked source cannot fake write
  baseline.
- Card activation from reviewed source only; manual operator directive
  respected; user constraints/safety never retired or clipped; conflict
  explicit.
- Catalog generation under ring saturation, tiny budget, optional drop, retry,
  failure and resume; no missing delta or duplicate repeated body.
- Provider adapters preserve roles, reasoning blocks, tool IDs and stable
  prefix; unsupported beta fields never sent. Native compactor remains
  available.
- Auxiliary invalid JSON, hallucinated ID, schema rejection, timeout, denied
  route, budget exceeded, unavailable provider, unsafe fallback; no authority
  escalation.

Hard gates: zero observed cross-scope disclosure, false success, duplicated
effects, unrecoverable references within promised retention, missing required
protocol responses, or hidden approval/safety constraint in fixtures. Reproduce
failures before broadening.

## 3. Benchmark matrix

Keep native Hermes baseline, existing Aphrodite, and new profiles independent.
Ablations: native deferral only; generic library/metadata only; receipt/ref
only; typed evidence query; request-scoped card/delta; deterministic recipes;
native execute_code; offline authored vs generated-reviewed cards; auxiliary
ranker; auxiliary extraction; provider-native dynamic messages; combined.
Control model/provider/version, prompt/tools, task fixture/revision, budgets,
cache cold/warm, actual plugin/version and scope. Pair randomized repeated live
tasks, independent success scorer; report all costs including failures and
auxiliary. No claim of savings from synthetic fixtures or unit test counts.

Tasks: short direct Q/A with no tools; source discovery and precise editing;
compiler repair with material warnings; repeated large JSON aggregation;
multi-step API workflow; explicit verbatim output; process pending/failure;
skill discovery/mid-session update; long context with old required evidence;
ambiguous/negative search; user approval; multimodal; cross-session and
concurrent agents; weak/small and strong models. Include task requiring exact
source where elision hurts. Measure capability blindness and fallback to
terminal in place of correct deferred tool. Include a task that needs no
procedural card at all.

## 4. Metrics

Primary: total attributed cost per independently successful task, success rate
with predeclared non-inferiority margin, latency distribution. Include actual
usage of main and auxiliary requests,
schema/directive/cached/read/write/reasoning tokens, retrieval/retries and
prewarm where relevant. Report unavailable vs estimated separately.

Additional: unsolicited raw output bytes/tokens delivered to primary model; raw
output requested or mandatory; fraction of eligible outputs served without raw;
necessary evidence recall vs opportunities; missed evidence, wrong projections,
unnecessary recalls, stale use, duplicate execution; tool/schema discovery
precision/recall, extra discovery turns; card activations, duplicates,
wrong/retired cards, active body tokens, cache prefix breaks; auxiliary
route/cost/quality; data-plane CPU/memory/storage and latency; privacy/effect
failures. Define eligibility before trial, report coverage, don't improve metric
by marking difficult cases exempt. Report both raw avoidance and task success; a
model that never gets evidence can appear cheap and fail every task.

Provisional target: maximize zero-unsolicited-raw delivery on eligible outputs,
with no meaningful task-success loss; no numerical savings promised.
Pre-register task-specific success margin and sample size. Compare deterministic
and auxiliary policies under same total cost and latency constraints. If
auxiliary preparation does not improve net economics or task reliability, leave
disabled.

## 5. Open questions and blockers

- Exact post-redaction pre-truncation native capture, trusted audience and
  scoped recovery.
- Whether host tool-search can advertise only selected cold core tools while
  preserving recovery/skills discovery and current dynamic schema validation
  across versions.
- Whether select_context can compose with native compressor without replacing
  it; provider-level cache/role compatibility, including mid-conversation system
  beta.
- How to carry delivery preference across approval and nested tool paths with
  actual unique call identity. No model-supplied scope.
- What minimal card/index size works for small models without discovery
  blindness.
- Does catalog emission commit survive budget drop, retries and ring turnover?
- Can optional auxiliary route be restricted to approved data boundary and
  billed accurately, including fallback? Test, do not assume.

Source observations not reproduced. This dossier adds proposals only; no runtime
code, skills, benchmark execution or production configuration changes.
