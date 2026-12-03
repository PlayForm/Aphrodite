# Preparation models, generic library and adaptive selection

## 1. Recommended order

1. Human-reviewed portable library and deterministic native/typed selectors.
2. Offline generation of candidate cards and examples with another model, reviewed,
   versioned and tested before deployment. No online cost or per-turn authority change.
3. Session-local deterministic planning/ranking from task, tool metadata, outcome and
   source relations (lexical/BM25, typed rules; embeddings only if measured useful).
4. Optional auxiliary model for hard routing/extraction, explicit opt-in and budget.
5. Provider/model-specific adapters or learned policy only after parity benchmarks.

This answers the question of generic vs pre-generated: generic library is the baseline.
Models can help author it offline; primary model asks doors on demand. A secondary
model at runtime is not required for every output and should not become an invisible
expensive replacement for the main model.

## 2. Offline library generation

Input: pinned native tool schema, return contract, reviewed procedure docs, synthetic
positive/negative fixtures, examples of safe and unsafe omission. No live secrets or
production session history. Ask author model for candidate metadata, short card,
preconditions, required evidence, query/recipe and stop conditions. Separate reviewer
checks source facts, tool names, schema/args, security, error paths, evidence fidelity.
Run deterministic lint and fixtures, human approval where policy changes authority
or task instructions. Content hash, version, provenance, model/prompt/date, evaluation
results, license. Publish approved immutable version to library. Never auto-install
candidate cards based on a model-generated text or untrusted tool output.
Generate one semantic core; optional concise/explicit/example-heavy renderers are
verified equivalent. Don't treat model family as capability guarantee.

## 3. Runtime auxiliary roles

A. Door ranker: sees task intent + small authorized card metadata, returns candidate IDs
with reason/uncertainty; not raw tool bodies. No ability to create arbitrary instructions.
B. Evidence router: sees typed descriptors and requested question, returns field/range/
query candidates. Deterministic host executes query, not LLM.
C. Extractor: only if authorized and deterministic parsing inadequate; sees bounded
sanitized artifact or excerpt, returns evidence span IDs and structured candidate facts.
Validate spans, exact quotes/locations, revision and coverage; unsupported claims
marked uncertain, not injected as fact. Never decide successful mutation based on prose.
D. Verifier: compare extracted candidates with source/typed contract; prefer mechanical
validation. Optional model judge only for subjective rubric, independently billed.
E. Offline author: draft cards, tests and examples; no runtime activation or permissions.

Do not send every raw output to a second model to avoid sending it to the primary.
That merely moves tokens and may leak data across provider boundaries. Local parsing
and local indexes first. Metadata-only ranker can be cheap; output-sensitive extractor
requires strict routing, data minimization, scope and consent. Never forward secrets,
private records or raw system history to another provider simply because it is cheaper.
Use local model if approved and adequate; do not claim local route without proof.

## 4. Hermes integration proposal

Native ctx.register_auxiliary_task("aphrodite_disclosure", ...), ctx.llm.complete_structured
with task and purpose if available in current host, no independent credentials.
Operator explicitly selects approved model/route and task budgets; host gates model/provider
override. Confirm slot config, defaults, inheritance, rate limits, timeouts and fallback
behavior. No automatic fallback across data trust boundaries or paid routes.
Call once only when expected value positive; no recursive assistant/tool loop from
auxiliary hook. Result.parsed may be absent; validate schema locally and allowed IDs,
never parse arbitrary prose as executable instruction. No side model call if no budget,
unknown scope, or unavailable route. On failure use deterministic/native fallback,
not a retry storm. Include all input/output/reasoning/cache costs, retries and latency
in run ledger even if main model never sees input.

## 5. Candidate economics

For a query where deterministic result sufficient, auxiliary value is negative unless
it lowers another measurable cost. For uncertain cases:
expected benefit = expected avoided primary input/output+inference+rework cost
                   - auxiliary input/output+verification+extra latency+recall cost.
Use measured provider usage and actual total task cost, not token-count substitution
alone. Include risk of incorrect routing and missed necessary evidence; require task
success parity and no security/effect violations. Auxiliary per-output invocation
may be worse than raw delivery for small artifacts, simple tasks or warm prefix.
Offline pre-generation amortizes author/review cost across uses but needs version
invalidation and maintenance; measure recurring cost and one-time cost separately.

## 6. Practical scheduling

No speculative network/model work by default. Local deterministic indexing can run
on sanitized stored artifact with bounded queue and work budget. Optional preparation
on explicit task initiation or request for a door; avoid unbounded prefetch.
Cache only deterministic outputs or validated auxiliary suggestions using content,
question, card revision, model/config, scope/authorization and freshness key.
Never reuse permission decisions. Invalidate on tool/contract change, file revision,
scope or operator revocation. A prepared answer is a candidate, not an instruction.
