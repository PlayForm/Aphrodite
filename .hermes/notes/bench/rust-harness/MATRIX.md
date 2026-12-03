# Experiment matrix - models, versions, topology, configuration

## 1. Version identity

Do not hardcode a single default model or assume all released binaries and plugin versions
are compatible. A cell key includes:

- Aphrodite binary artifact version + exact SHA-256 + source commit + build features.
- Aphrodite-Hermes loader revision/release, dylib artifact digest/version and ABI handshake.
- Hermes executable version + source commit/digest + supported CLI/event/storage dialect.
- Headroom/RTK pins or release artifact provenance when available; unknown historical pins
  stay unknown. Never fetch vendor HEAD when reconstructing an old release.
- OS, architecture, toolchain, backend/runtime and machine class for timing.
- Provider, exact requested and served model identifiers, API mode, model snapshot/date,
  context window if known, reasoning effort, sampling, cache settings, toolset.
- Task/fixture version, policy config digest, topology, repetition, seed (if honored).

Binary and plugin version tracks are separate. Development package version and README
version can differ. Probe actual running process, not docs. Archive version inventory
from authorized release assets/tags; verify signed/checksummed artifacts where available.
Old assets may not run on the current platform or current Hermes: mark Unsupported
with reason, never silently substitute latest. Do not install historical untrusted code
on operator host; isolate and require explicit opt-in.

## 2. Canonical topologies

| ID | Plugin | HTTP route | Purpose |
| --- | --- | --- | --- |
| hermes-native | absent/disabled verified | direct provider | true control |
| plugin-inline | loaded verified | direct provider | isolate plugin effects |
| proxy-cache | absent | cache listener | actual cache route effects |
| proxy-token | absent | token listener | actual token route effects |
| plugin-cache | loaded | cache listener where supported | combined route |
| plugin-token | loaded | token listener | combined route |
| plugin-dual | loaded | independently proven cache/tool + token routing | full integration |
| proxy-pass | absent | proxy with compression/cache disabled if supported | routing overhead |

Topology is effective behavior, not process count. Starting both listeners doesn't prove
agent traffic reaches them. Validate plugin handshake, sentinel eligible tool output,
hook event and HTTP route evidence. Reject degraded-to-off treatment, stale binary,
wrong provider or route. Record absent feature as Unsupported, missing proof as
InvalidSetup. Distinguish tool relay from proxy mode; don't assume cache=no relay.
For old live baseline import plugin-inline, old live off hermes-native, old replay
baseline replay/direct estimate. Legacy full is ambiguous unless route evidence exists.

## 3. Model/provider coverage

Explicit inventory configured by operator (not automatically every catalog model).
Support OpenAI-compatible chat/responses, Anthropic, other modes Hermes actually supports,
local model servers, gateway-routed aliases. A requested alias may resolve dynamically;
capture served model/provider if observable. Model identity unknown -> no claim of
version-controlled comparison. Probe provider/tool/schema availability without paid inference
where possible. Credential env/keyring references only; no secret values in manifests.
Pricing snapshots versioned by effective date, currency, route, cache/read/write/reasoning
and service tier; missing price means unknown cost, not free.

Separate smoke matrix (one cheap authorized model, few tasks), representative matrix
(small/large, local/remote, reasoning/nonreasoning, provider families), full configured
matrix (all eligible versions/models/policies), and targeted regressions. Use factor
selection and blocking to avoid Cartesian explosion. No live calls by default.

## 4. Policy axes

Current feature knobs: tool/terminal thresholds, code multiplier, preview family/cap,
essential bypass, CCR retention/backend, recursive depth, prefetch, directives, flow
budget, poll worker, chain split, auto-expand when supported, context-engine index
offload, tool relay, proxy cache. Pin effective values and whether actually active.
Do not equate parsed config with implemented behavior. Separate future virtualization
flags (result audience, semantic receipts, request selection, relational schemas)
only after they exist. A/B one factor, then interactions; baseline identical Hermes
and toolset except treatment. If plugin adds schemas/directives, account for their tokens.

## 5. Scheduling

Matrix expansion returns stable CellId from canonical manifest + artifact/task/policy
digests + replicate. Attempts have unique IDs. Pair by task/model/provider/Hermes
version and replicate within same time block, randomized order seeded independently
of model seed. Cold/warm conditions are separate cells. Fresh workbench and state for
every independent replicate. For warm cache, prewarm using explicit protocol, account
prewarm usage separately and include in economic totals where applicable.
No cross-cell cache leakage or response reuse in live behavior unless cache treatment.
Interleave versions to mitigate model drift; don't claim reproducibility of remote
mutable model aliases. Record rate-limit/quota and infrastructure aborts separately.

## 6. Capability gates

Adapter per external contract revision, not one code fork per model. Detect CLI flags,
stream event fields, usage source, profile/session isolation, artifact API endpoints,
metrics names, storage schema, plugin/ABI compatibility. Use tolerant readers (unknown
fields retained where safe), strict mandatory fields, normalized missingness.
Allow legacy driver only if real behavior/evidence proven without Python glue.
Never recreate native agent loop in Rust and call it a Hermes benchmark.
