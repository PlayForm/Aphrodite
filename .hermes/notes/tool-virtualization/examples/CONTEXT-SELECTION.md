# Context selection and knowledge accounting

## 1. Request-only transformation

Current Hermes ContextEngine.select_context is a request-local pre-generation seam,
separate from compression. It may return None to keep original. The optional Aphrodite
engine at the pinned plugin revision does not implement native fallback compaction.
Do not replace native compressor until equivalent fallback exists.

```python
from copy import deepcopy

def select_context(request_messages, *, conversation_messages=None,
                   incoming_message=None, budget_tokens=0):
    # Pure request projection. No mutation to history, even nested lists.
    if not trusted_policy_ready():
        return None
    candidate = deepcopy(request_messages)
    # Conceptual: only replace tool bodies with proven scoped recoverable references.
    # Preserve tool_call_id, tool names, role order, multimodal/provider metadata.
    for index, row in enumerate(candidate):
        if row.get("role") != "tool":
            continue
        if not eligible_historical_result(index, candidate):
            continue
        replacement = checked_observation(row)
        if replacement is not None:
            row["content"] = replacement
    if not validate_complete_tool_groups(candidate):
        return None
    return candidate
```

Helper names are proposed, not implemented. Use native message grouping and provider
validation, not just a set of IDs. A shallow copy of request messages is insufficient
for nested tool arrays. Protect newest active turn and unresolved dependencies.

## 2. Example request before/after

Before: system, user, assistant(call_a), tool(call_a, old full build log),
assistant(call_b), tool(call_b, current error), assistant reasoning.

After: same rows and IDs, tool(call_a, old verified ref), tool(call_b, current full error).
Durable transcript remains original. A later selection may restore the old log.
Never remove only tool(call_a). Only whole completed groups may be retired once no
provider or reasoning dependency remains; keep unresolved failure and approval.

## 3. Residency example

```text
t0: read_file exact region -> captured and delivered
t1: provider request contains region -> resident
t2: selector replaces body with scoped ref -> referenced, not resident
t3: model needs source -> recall exact region
t4: file changes -> old evidence still historical, invalid for current edit
```

Hermes native dedup can refuse a repeated read even if Aphrodite hid content after delivery.
Track delivered, referenced, resident, and invalidated separately. No fake baseline on
signature projections. Until host read-tracking integration exists, retain essential
read_file/skill_view bypass and native behavior.

## 4. Observation lifecycle controls (earlier proposal preserved)

Keep: retain working-set body. Hide: replace eligible body only after durable proof.
Recall: restore exact selected content. Narrow: retrieve field/range. Pin: protect reference
and nested dependencies for promised lifetime. Release: remove working-set pin, not
unconditionally delete stored data. Initially internal deterministic operations; expose
manual control only if models benefit. Any scope/authority change invalidates access.

## 5. Cache economics worked example

P=50,000 warm prefix tokens; S=30,000 removed; d=0.1 relative cache-read price.
N=5 requests, no additional write premium:
keep = 5 * .1 * 50,000 = 25,000 uncached-equivalent tokens.
rewrite = 20,000 * (1 + 4 * .1) = 28,000.
Rewriting is worse here, despite 60% context reduction.

At N=10: keep=50,000, rewrite=38,000, savings=12,000.
Break-even N*d*S > (1-d)*(P-S) + extra write premium.
Actual cache prefixes, TTL, pricing, suffix, recalls, and retry cost differ per provider.
Measure, do not claim these illustrative values as observed savings.

Prefer first-delivery projection; preserve warm prefix unless hysteresis threshold is met.
Cold cache or hard context pressure can justify reclaim. Stable tool schema order matters.
