# Proposed inference plane - working sets and source relations

Status: research design; implementation deferred until ARRT migration and P0 gates complete.

## 1. Two delivery boundaries

First delivery: suppress redundant result fields before they become part of a provider
cache prefix. Prefer this for verified acknowledgement and schema-aware projection.

Historical delivery: use Hermes ContextEngine.select_context for request-local masking
or retrieval. Maintain durable transcript and exact references. Use copy-on-write nested
structures; preserve system/user constraints, latest task and actionable pending calls.
Never remove isolated tool results or assistant tool calls. Keep provider-native reasoning
and tool pairing metadata intact. Treat a whole assistant tool round and its results as
an atomic group for removal. A synthetic summary must not masquerade as user instructions
or as an executed tool result.

Alternative: use LLM request middleware initially for carefully validated provider-specific
changes, leaving the built-in context engine active. It runs later than context selection;
do not assume it is before every provider sanitizer or cache-breakpoint computation.
Prefer the dedicated selector for durable supported design once native fallback is established.

Current Aphrodite engine disables compaction; replacing Hermes without equivalent fallback
can cause context overflow. Evaluate a delegate/wrapper or an upstream composable selector
hook rather than disabling native summarization. Reproduce /compress, reset, model switch,
child-agent clone, retries, failed turn and resumed session.

## 2. Residency and knowledge accounting

Captured, delivered, referenced, resident and invalidated are distinct states.
Native file dedup tracks whether a file range was served to the model within a compaction
generation. A transformed or subsequently masked read must not be recorded as if exact
content were resident. Start by preserving current essential read/skill bypasses; use
explicit projected reads only with a compatible read-tracking contract. Add a trusted
delivery/residency notification upstream if necessary. A model must be able to recover
a previously masked result even when native duplicate-read guards would reject re-reading.

Maintain unresolved evidence in the working set: open failures, unverified edits, user
constraints, branch and revision, pending processes, and next-step dependencies. Retire
completed observations after verification at the relevant revision. Preserve competing
hypotheses and uncertainties until resolved. Never infer task completion from exit zero alone.

## 3. Cache economics

Smaller context does not necessarily mean lower billed cost. Let P be a warm prefix,
S tokens removed, d the cache-read price divided by uncached price, N expected subsequent
requests, and W additional cache write premium in equivalent uncached-token units.
Assume the first rewritten prefix is uncached and later requests hit:

```text
keep = N*d*P
rewrite = (P-S)*(1 + (N-1)*d) + W
rewrite beneficial if N*d*S > (1-d)*(P-S) + W
```

This is a simplified model, not a provider pricing quote. Add expected recall, retries,
cache TTL, output cost, newly growing suffix, reasoning tokens and provider-specific
write charges in actual measurements. If cache hit data is unavailable, measure cold/warm
scenarios separately; do not claim a discount. Prefer stable schema ordering and stable
prefixes. Hermes native pruning already implements hysteresis and cold-cache policy.

For individual delivery choices estimate expected end-to-end cost, not compression ratio:
delivery tokens + probability of recall * recall cost + extra model invocations + expected
failure/rework cost. Use deterministic semantic rules first, then calibrate by model/tool/
task on held-out traces. Do not add a summarizer LLM unless it improves the measured objective.

## 4. Source relation index after ARRT

Do not prescribe directory paths until the ongoing renaming pass lands. Use the current
taxonomy skills and post-migration source tree as authority. Atomic files and kind-named
exports provide a semantic index, but names are not proof of dependency.

Proposed source relations: declaration, signature, implementation, imports, exports,
module edges, incoming references, tests, revision and change impact. Build on a syntax
parser/compiler-derived facts where practical, with revision fingerprint and feature/cfg
awareness. Expose bounded relation queries via search/read; do not add a separate tool for
each projection. Include exact source ranges and revision. Respect read-before-write
requirements; a signature projection does not establish full-file knowledge.

Example: instead of reading several namespace indexes, ask for a policy's signature,
dependencies and corresponding tests. Then retrieve only the relevant implementation
when editing. The index is a derived artifact; invalidate on file/manifest/feature change.
Measure discovery and read amplification as well as file size. Compare equivalent
pre/post-migration tasks; excessive atomization can increase navigation cost.

## 5. Catalog and retrieval policy

The current [session catalog](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite/Source/Session/Catalog/Fn.rs)
already emits marker and file deltas. Preserve stable ordering and compact deltas; investigate
whether watermarks should advance on actual delivery rather than string assembly when a
request is retried or rewritten. Do not inject a full catalog every inference. Index
provenance and revision rather than merely latest marker. Rank recall by explicit references,
pending dependencies, exact symbol/path, recency and query; avoid speculative bulk expansion.

Evaluate model-directed recall, deterministic recent observation masking, dependency-aware
selection, and selective prefetch as separate ablations. Avoid duplicate retrieval loops,
self-recompression, cyclic expansion and retrieval amplification.
