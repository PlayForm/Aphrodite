# Demand-driven observation - do not load output by default

## 1. Contract

Keep exact permitted sanitized native output in an authorized bounded data
plane. Primary model receives the least sufficient representation, not a summary
of everything. Tool-call/result pairing remains mandatory. Acknowledgement is a
truthful result, not an empty success or fabricated execution. Exceptions for
necessary evidence, user-facing output, approvals, security, multimodal,
partial/error state and unsupported contracts. Code consumers receive exact
native shape; do not make nested execute_code read a model receipt. Prior
audience/redaction/scope/durability gates are mandatory.

Modes (same prior delivery taxonomy, with finer Project types):

- Ack: verified side effect/result state, only if no data needed.
- Reference: type, coverage, scope-bound recoverable handle, minimal decision
  signal.
- Project: exact field/count/range/delta/diagnostic/aggregate with provenance.
- Compress: conventional CCR preview where typed projection not yet reliable.
- Full: explicit evidence demand or safe/native fallback. Bounded and truthful
  coverage.

No model input contains raw output merely because a tool produced it. If the
task requests raw output for the USER, deliver through supported user
artifact/channel when possible, keeping verified pointer and provenance in model
context. If the model must reason about exact content, expose the required
bytes. Do not claim a user artifact was delivered without a real supported
delivery channel. Never hide a result that is necessary to satisfy the user's
request.

## 2. Decision order

Host authority -> capture boundary -> audience -> native contract ->
outcome/coverage -> explicit evidence need -> mandatory decision signals ->
proof of recovery -> deterministic projection -> receipt/ref -> optional bounded
reveal -> native fallback. Unknown semantics, unavailable proof, missing
audience, unverified or partial mutation, blocked approval, meaningful error,
code/image data, unsupported host: fail open for delivery only; authorization
stays fail closed. No auto-retry of effects.

A result is eligible for no raw delivery only when:

1. trusted Model audience, known execution contract and scope;
2. outcome, effect state, verification and actionable uncertainty are
   represented;
3. no explicit full/range evidence requirement is ignored;
4. every claimed recoverable handle resolves for authorized retention;
5. native read-tracking and provider message pairing preserved;
6. output omitted is redundant for current decision, not just expensive. For
   unknown case, preserve existing safe delivery; log reason. Do not optimize
   threshold by byte length alone. A five-character answer can be essential; a
   100KB log can be noise.

## 3. Native tool overloading coverage

| Native family                       | Minimum observation                                                         | When open more                                                                         |
| ----------------------------------- | --------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| terminal build/test/fmt             | verified exit + counts, actionable errors/warnings, ref                     | diagnostic spans, exact log requested, unparsed/truncated output                       |
| terminal arbitrary                  | native status + output/ref only where known                                 | command stdout is requested data; unknown parsing -> full                              |
| process_manage                      | process ID, running/exited state, new delta, exit                           | log range, errors, interactive prompt, pending approval                                |
| read_file                           | native exact requested page initially; explicit structural projection later | edit baseline, exact text, ambiguities; essential bypass until integration             |
| search_files                        | native count/files_only when sufficient; grouped matches                    | exact matches with lines/context, continuation                                         |
| write_file/patch                    | mutation status, paths, verification, warnings                              | conflict, partial effect, diff needed; preserve native read-before-write               |
| execute_code                        | stdout deliberately emitted by program, status, errors, reset               | nested outputs only via code/explicit authorized retrieval; no inner transformation    |
| web_search/web_extract              | source IDs/URLs/dates, exact relevant passages                              | citations, contradicting evidence, unparsed page                                       |
| browser/computer_use                | state/action, changed nodes, required image                                 | visual reasoning, dialog, unknown action state                                         |
| delegate_task                       | child outcome, findings + exact evidence refs                               | child uncertainty, failed scope, conflicting findings                                  |
| skill_view/skills_list/skill_manage | native authoritative allowed procedural result                              | explicit resource load; preserve guards and safety, no raw compression of active rules |
| memory/session_search               | native semantics and scope                                                  | explicit historical evidence, provenance; don't hide consent/mutations                 |
| todo/cron/user interaction          | state transition, remaining work/IDs                                        | failure, confirmation, required user input                                             |
| MCP/connectors                      | typed output schema projection + isError/resources                          | consent, unrecognized schema, exact fields, multimodal                                 |
| Aphrodite own                       | native marker/retrieval/catalog results                                     | bounded explicitly selected views; avoid recursive recompression                       |

No blanket same-name override. Implement coverage matrix per host version and
actual result shape, including agent-inline tools. Preserve native call
arguments except validated delivery-only controls, never change semantics after
approval. Full overloading means every eligible path participates in delivery
policy, not all tools replaced by custom handlers. Track negative coverage for
native/exempt paths.

## 4. Query before recall

Store normalized typed index alongside exact content; don't re-tokenize or
recursively expand entire blob to answer a count or field query. Query
operators: exists, count, select fields, filter, distinct, group, sort, bounded
sample, line range, JSON path, diagnostic span, diff hunk, compare revision.
Query untrusted values as data; no shell interpolation or arbitrary SQL/regex
without limits. Exact selected field provenance: ref, content digest,
range/field, revision, coverage, truncation/redaction, query spec. Return
explicit not found, partial, missing index, stale, unavailable, ambiguous; never
mistake absent index hit for absence in body. Retrieval budget limits total
scan, expansion, CPU, bytes, nodes, depth and output tokens. Paged result cursor
scoped and version-pinned. Index build deterministic; use optional auxiliary
extraction only after typed exact candidates available.

## 5. Just-in-time delivery and retention

Stage capture at post-redaction/native verified boundary. Never store early raw
terminal secrets. Publish reference only after checked recovery (earlier
contract). Delivery ledger records why data was shown: explicit user request,
model query, procedure dependency, host-required error, unknown fallback.
Separate original capture bytes, delivered bytes, retrieved bytes, program-only
bytes, user artifact bytes and auxiliary input tokens. Proposed default in
strict demand profile: auto_expand disabled, optional preview tiny, recall
catalog delta only when useful, no repeated orientation, no bulk full body
retrieval as a side effect of search. Legacy mode unchanged. Model can always
explicitly demand evidence through authorized retrieval; do not make it
repeatedly explain why. Necessary uncertainty should be cheap to reveal.
