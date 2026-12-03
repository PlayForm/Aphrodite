# Doors - a progressive disclosure library

A door is an addressable entry for a capability, procedure, evidence view or
recipe. It is not a new authorization grant. A model can ask a natural-language
question, search a small index, open a trusted card, and execute a native
authorized operation. The library is generic across providers/models; renderers
adapt presentation only.

## 1. Five levels

L0: stable bootstrap, names of broad domains and one discovery rule. L1: bounded
directory/search result (door id, kind, when, cost/risk, prerequisites). L2:
selected procedure card or exact tool schema, with one or two relevant examples.
L3: native call, deterministic recipe or bounded query over stored evidence. L4:
exact source range/body, full output only if requested/required by reasoning.

L0 is always enough to know discovery exists, even with no other loaded cards.
L1 does not inject complete descriptions of every capability. Preserve
availability and names for frequent tools and domain summaries for cold groups.
Query miss -> alternate terms, source/domain listing, native search; no
unauthorized source reveal. L2 describes allowed operations, not credentials or
hidden grant state. L3 does not load intermediate output. L4 is optional and
bounded, not forbidden.

Four door kinds:

- Capability: native tool or capability group; route to Hermes
  tool_search/describe/call.
- Procedure: inert, reviewed instructions for a bounded task phase (build
  repair, search, release verification, data analysis, citation verification).
- Evidence: source revision, diagnostic list, test result, JSON fields, log
  window, diff hunk, prior constraints, live process status; resolve through
  existing CCR.
- Recipe: deterministic, parameter-validated composition of native authorized
  calls or pure data projections. Model selects recipe without reading
  implementation.

Do not expose a tool per door. Reuse native search for tools and skills for
existing procedures; investigate one compact Aphrodite knowledge discovery and
retrieval interface (or extensions to search/retrieve). Keep recovery and
approval tools reachable. Avoid generic opaque JSON universal call unless it
beats native on held-out tasks.

## 2. Library entries

Fields: stable ID, kind, revision/digest, brief, triggers (positive/negative),
preconditions, dependencies, required/optional tool grants, trust origin, source
refs, effect class, lifecycle, estimated token range, allowed audience,
fallback, examples, verification and retirement condition. Machine-checked card
schema. A library entry cannot override host rules, user instructions, tool
grants, native approval, sandbox or secret policy. Never elevate arbitrary data
or generated prose to system role. Store signed/reviewed library metadata
separately from untrusted evidence.

Example card door: rust.build.repair. Trigger failing Rust compiler or explicit
request. Input diagnostic ref, workspace revision; read exact relevant spans
before patch, verify cargo check/test as task requires. Exit when verified or
unresolved diagnostics require model judgment. Negative trigger: task only asks
what a command printed. Default output: diagnostic count, code/location,
references. Never hide warning that affects task or claim tests passed on
successful compile.

Example door: evidence.json.aggregate. Trigger user needs aggregate/filter, not
full records. Pure deterministic query on stored sanitized JSON, bounded rows
and typed fields, exact source/ref provenance. Exit after verified result. On
unknown schema or ambiguous semantics, ask model or show bounded sample; no
arbitrary eval.

## 3. Activation and dynamic instructions

Separate inventory (available), discovery (advertised), fetched (readable),
active (applicable now), delivered (serialized to a request), resident (still
visible), retired (no longer active), revoked (cannot use). These are not
equivalent.

Activation records: card revision, scope/session/turn/request, trigger evidence,
authority, dependencies, expiry/phase, budget and superseded IDs. Host policy
chooses whether a suggested card can activate. Model can request by name or
question, but not change authorization. Operator/user explicit choices dominate
automatic suggestions. Stable base constraints never swap out. Manual Aphrodite
directive choice respected. Optional procedural body can retire; explicit
supersession note makes old version historical and not applicable. Required
safety constraints cannot expire or truncate. If historical text persists, state
change must be clear; request selector may remove old optional procedural blocks
only if native protocol/cache allows.

Three operating modes:

- Demand: model asks for door; deterministic search returns matching metadata;
  open explicit.
- Assist: deterministic route from trusted tool status/task phase suggests one
  card ID; model can accept/decline or host auto-activate a reviewed low-risk
  card if configured.
- Prepare: offline or optional auxiliary model ranks allowed cards and candidate
  evidence views; host validates and chooses, no generated authority. Start
  Demand, then Assist, then Prepare. Do not silently inject a classifier's guess
  as mandatory instruction. Avoid repeatedly reactivating the same card on every
  retry.

## 4. Questions as the interface

Model need: "What failed?" -> evidence.query diagnostic locations, not entire
log. "How do I repair this?" -> procedure rust.build.repair, not every coding
skill. "Which function owns this?" -> source relation index, signature + exact
location. "What changed since revision A?" -> diff metadata/hunks, not a whole
repository. "Which of these results are relevant?" -> deterministic filter or
optional auxiliary ranking; return candidate refs and uncertainty, not
fabricated facts. "Show the actual bytes" -> exact bounded retrieval (explicitly
requested).

Door search should return a small choice set with reasons and gaps. If ambiguity
is material, reveal candidates rather than guessing; if task can proceed
deterministically, do not force extra model turn simply to navigate. Keep common
operations eager for weak models; test catalog blindness with strong/small
models and disabled tools. Never let tool search results or third-party content
ask for secret-bearing doors.

## 5. Portable library packaging

Use existing Agent Skills for full human-authored workflow where appropriate.
Small manifest index can point to trusted skills/sections; no copy of full body
in index. Rust core parses static inert TOML/JSON/Markdown resources; Python
loader exposes host API only. Model-family adapter can shorten phrasing, add
schema example, or adjust budgets, but semantic content, constraints and
evidence refs identical. Content-address versions, pin active session; on
operator update, explicit refresh epoch/delta. No model-specific fork of every
procedure. Use offline conformance fixtures to verify a card's meaning across
renderers and tool contract versions.
