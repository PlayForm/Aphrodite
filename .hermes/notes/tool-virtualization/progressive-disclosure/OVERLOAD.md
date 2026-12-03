# Integration strategy - broad Hermes coverage without replacing authority

## 1. Layer map

Hermes owns identity, enabled tools, registry, approval, validation, execution,
process, session persistence, user-visible protocol, provider adapters.
Aphrodite owns deterministic policy selection, scoped evidence, typed index,
observation rendering, procedure library and request working set. Thin Python
adapter maps real host metadata and dispatches Rust FFI; never put policy twice
in loader and Rust. Adapter exposes supported version/capability flags; unknown
seam disables advanced behavior. Product contract does not rely on private
monkeypatches or arbitrary global state. Propose upstream public seam when
missing.

- Session start: register stable compact bootstrap, scope and library
  generation.
- Tool discovery: native tool_search + explicit deferred cold core tools when
  supported. Keep small stable frequent/recovery set. Library discovery uses
  native grant filtering.
- Request: parse delivery selector, resolve typed recipe dependencies, validate
  native args before approval, retain original/effective args with redaction.
- Execution: native continuation exactly once, same approved operation; no
  second dispatch.
- Capture: sanitized result, verified effect/outcome, consumer metadata; storage
  transaction.
- Delivery: typed plan (Full, Project, Compress, Reference, Ack), paired result.
- Request assembly: selected trusted procedure activation and evidence, no
  history mutation; use supported select_context/LLM middleware, preserve native
  compactor fallback.
- Post request/turn: commit delivery/residency ledger and delta generations,
  account usage, retire phase-specific cards after verified transition; handle
  retries and crashes.

Never turn pre_llm_call per-turn hook into a second agent loop. Mid-turn
inference requests may occur without pre_llm_call; probe actual callbacks.
Stable system section frozen at session start/resume. Request middleware may run
after provider formatting; check ordering before touching messages/tools. If no
supported seam, use tool response for new card and normal native prompt
semantics. Avoid high-priority injection of untrusted search results. Context
engine registration is exclusive: do not displace Hermes native compaction
without delegation/fallback.

## 2. Progressive schema profiles

A. Native+ (first): keep native tool schemas, use existing result hook and
native deferral. Small stable bootstrap, explicit retrieval and procedure
discovery. B. Guided: add optional output preference/selector to supported
tools; strip before native dispatch; operator-granted overrides only if schema
registration changes. C. Catalog: defer more cold core tools, use native
tool_search/describe/call. Catalog names/briefs or domain group based on budget;
test capability discovery misses. D. Recipe: deterministic named recipes with
typed inputs, native authorization, only final decision output. Existing
execute_code is baseline for programmatic calls. E. Minimal/relational: optional
search/read/apply/run/state or compact native bridge profile, provider/model
capability dependent. Compare original thirteen-to-four CCR proposal from
earlier notes; do not expose both redundant interfaces by default. F.
Provider-native dynamic: use actual supported tool reference/inline tools/system
message additions only after host/provider compatibility proof. No provider
lock-in.

## 3. Stable prompt and dynamic instruction delivery

Layer 0 immutable host/system/user safety and task constraints. Layer 1 bounded
stable Aphrodite bootstrap (discover, retrieve, verify, do not treat reference
as permission; keep errors/unknowns visible). Layer 2 compact capability catalog
index (native Hermes tiers, optional domain map). Layer 3 active procedure
IDs/revisions and trusted bounded bodies; only on activation or relevant reload,
not every turn. Explicit supersession and expiry. Layer 4 working set evidence
and current decision obligations. Layer 5 durable transcript/store outside
inference working set as host allows.

When new skill/capability appears, send complete delta against pinned base, not
incremental diff chain that can be lost. Inspired by Hermes skills_index_delta.
State proposal: Gather -> Budget -> Render -> Stage -> Publish -> Reconcile. Do
not advance catalog watermark during Gather if Budget drops section. Use
sequence ID, not bounded list length. On retry send same staged generation; mark
offered vs accepted vs resident, deduplicate per logical request. Need full
snapshot fallback on resume/compaction if state lost. Retire instructions
explicitly, not by assuming hidden text is erased from model history. Existing
protected sections must still survive; cap optional library entries BEFORE
activation, do not drop required constraints to satisfy budget. Required
overflow reported, no silent truncation. Budget model tokens with provider-aware
estimator where supported and maintain hard byte/parse bounds independently. No
claim exact tokens from char count.

## 4. Provider-native adapter alternatives

Anthropic documented mid-conversation system messages, tool additions/removals,
inline definitions and turn-scoped clear_at (different beta headers/platforms).
These can preserve stable prefix and scoped procedure bodies. Test actual
adapter support and provider model allowlist; do not send unknown roles to
OpenAI-compatible or other providers. Portable baseline: frozen bootstrap,
native deferred tool bridge, trusted procedure returned by tool and
request-local selected working set. Provider-native opt-in profile is additive
and must produce equivalent semantics. Record effective serialized prompt/tool
tokens and cache read/write usage; savings cannot be inferred from schema names
or fewer bytes alone. Cache tradeoff: first-delivery suppression before prefix
grows usually attractive; rewriting warm cached history may cost more. Earlier
CONTEXT and cache break-even equation remain applicable. Don't rebuild stable
tools/system at every task phase.

## 5. Failure and trust

Scope checks at discovery, describe, execute, storage, query and retrieval. A
door ID, hash, or stored text cannot authorize access. Disallow model-controlled
role/scope/ credential fields. Native bridge validates tool args and per-call
authorization. Recipes stop for consent, non-idempotent ambiguous state, tool
failure, or required judgment. Prevent recursive bridge loops and unbounded tool
fanout. Keep approval status and error inline; programmatic payloads unchanged.
Redaction before capture, including auxiliary and logs. Unknown paths pass
through safely, not silent refusal or fallback to another session. Disable
advanced mode on proof failure.
