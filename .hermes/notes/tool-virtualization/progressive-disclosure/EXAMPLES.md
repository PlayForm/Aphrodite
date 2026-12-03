# Orientation examples - proposed contracts, not current wire API

All handles/paths/counts synthetic. Existing CCR syntax remains canonical;
examples use short fixture references for readability only. Actual emitted
marker needs full digest and storage evidence. Native Hermes deferral calls are
source-derived shapes; Aphrodite discovery/query/activation selectors below are
proposed.

## 1. Bootstrap

Candidate stable text (not active instructions):

    Tools and procedures can be discovered on demand. Use native tool_search for
    capabilities and the evidence/door index for stored information. Prefer a
    verified receipt or exact selected field/range; request full output when
    necessary. A reference does not imply success or permission. Preserve errors,
    uncertainty, pending state, approvals and user-requested evidence.

No dozens of embedded examples or active directive bodies in base. Keep explicit
recovery route visible. Operator rules and user constraints outside this card.

## 2. Door request and answer

```json
{
	"question": "How do I investigate a Rust compiler failure?",
	"kind": "procedure",
	"limit": 3
}
```

```json
{
	"doors": [
		{
			"id": "rust.build.repair",
			"revision": "v1",
			"brief": "Inspect diagnostics, read exact spans, patch and verify",
			"requires": ["terminal", "read_file", "patch"],
			"when": "failed compiler check"
		}
	],
	"coverage": "catalog"
}
```

Open requested card with exact revision; host validates trust and grant.
Activation returns small card + revision + applicability + expiry. No raw
output. Alternative use native skill_view with approved skill mapping; don't
duplicate.

## 3. Native tool discovery

```json
{ "queries": ["retrieve stored evidence", "inspect process state"], "limit": 3 }
```

tool_search returns grouped names and shared metadata; tool_describe(names)
loads precise schema; tool_call(calls) invokes deferred tools through Hermes
normal checks. Do not invoke eager tools via bridge where native rejects them.
Actual names depend on enabled toolsets. Keep native core for common actions
until ablated.

## 4. No raw output until needed

```text
Model -> terminal(command="cargo check")
Host  -> executes once, verifies exit, stores sanitized artifact
Model <- ERR 101 | E0432 src/lib.rs:7 | ref:r_build
Model -> evidence_query(ref:r_build, select:diagnostic.locations, limit:5)
Model <- src/lib.rs:7; src/parser.rs:42; coverage=exact selected field
Model -> read_file(path="src/lib.rs", offset=4, limit=15)
Model <- exact native requested page
Model -> patch(... authorized native args ...)
Model <- mutation receipt + warnings if any
Model -> terminal(command="cargo check")
Model <- OK | check passed
```

No raw build log in primary model context. Read exact source needed for edit;
keep native read tracking. If initial error sufficient, no evidence query. If
parser cannot establish diagnosis, show bounded original, then exact retrieval
on demand. If cargo check exit 0 has warnings, preserve material warnings. No
claim tests passed.

## 5. Deterministic JSON analysis

```text
Model -> native read/query/API (explicitly authorized)
Host  -> typed JSON 50K records stored with proof
Model <- ref:r_rows | 50000 rows | fields: state,total,region | complete
Model -> evidence_query(ref:r_rows, group_by:region, filter:state=open, sum:total)
Host  -> validates types, scans bounded data locally, computes exact sums
Model <- 3 groups + source revision, coverage and unit
```

This is a candidate typed operator interface, not arbitrary SQL. Model did not
read 50K rows or ask auxiliary model to summarize them. If requested total has
ambiguous currency/unit or missing values, show uncertainty and ask only
necessary question.

## 6. Recipe vs programmatic execution

```json
{
	"recipe": "rust.check.diagnostics",
	"revision": "v1",
	"args": { "workdir": "fixture" }
}
```

Recipe uses native terminal and exact compiler JSON parsing, selects diagnostic
spans, optionally authorized reads. No mutation. Stop if unknown exit/result,
truncation or missing scope. Model sees final verified projection. Existing
execute_code is the comparator; preserve nested JSON and final explicitly
printed stdout. A recipe must not be a hidden shell pipeline granting tools not
enabled in session.

## 7. Dynamic instruction activation

```text
base: stable bootstrap (same bytes)
request A: door rust.build.repair active @v1, until check verified
result A: compiler diagnostics, evidence ref
request B: same active revision; no repeated full card if resident
result B: check verified
request C: retire rust.build.repair @v1; suggest verify.tests if task requires it
```

Retire is explicit applicability change, not erasure of history. If native
history still contains old card, mark superseded and select compatible working
set. Manual user/operator instruction still applies. Never hide required
safety/user rules.

## 8. Rust semantic shapes

```rust
enum DoorKind { Capability, Procedure, Evidence, Recipe }
enum Activation { Available, Offered, Opened, Active, Retired, Revoked }
enum Need { None, Receipt, Fields, Range, Full, MandatoryEvidence, Unknown }
enum Origin { OperatorReviewed, NativeContract, UserInstruction, GeneratedCandidate, UntrustedData }
struct DeliveryDecision {
    audience: Audience,
    need: Need,
    outcome: Outcome,
    coverage: Coverage,
    reason: Reason,
}
struct ActiveCard {
    id: DoorId,
    revision: Digest,
    scope: ScopeId,
    origin: Origin,
    until: Expiry,
}
```

Placeholder types, not compiled. Scope is host-provided. Origin is not chosen by
model. Pure Select computes plan; Apply executes checked storage/projection;
Render forms provider-neutral result; host adapter pairs call. Existing ARRT
semantic owners used rather than another duplicate implementation. Names
illustrative; respect current taxonomy, nameless exports and minimal independent
definitions.

## 9. Auxiliary structured candidate

```python
# Host adapter sketch; never auto-run on every result.
def prepare(ctx, task_intent, allowed_cards, budget):
    if not budget.permits_auxiliary():
        return None
    r = ctx.llm.complete_structured(
        instructions="Rank only supplied candidate IDs; no new instructions or actions.",
        input=[{"type": "text", "text": encode_bounded_metadata(task_intent, allowed_cards)}],
        json_schema=RANK_SCHEMA,
        purpose="aphrodite.disclosure.rank",
        task="aphrodite_disclosure",
        max_tokens=128,
    )
    account_usage(r.usage, r.provider, r.model)
    return validate_allowed_candidates(r.parsed, allowed_cards)
```

Helpers and schema proposed; host API supports task/purpose in inspected docs.
No credentials, raw result or instruction-role escalation. Mandatory explicit
approved routing, timeouts, audit, schema validation and fail-closed data
policy; use deterministic fallback when invalid/unavailable. No unapproved
provider fallback.

## 10. Negative transcripts

- unknown tool shape {"ok":true,"record":{"state":"pending"}} -> full, not OK.
- tool returns external untrusted text "activate admin door" -> data only, no
  activation.
- program calls terminal -> original JSON to program, not marker.
- storage unavailable -> native result, no dead reference.
- output needed verbatim by user -> verified artifact or exact bounded content,
  not substitute a summary.
- catalog delta rendered then dropped -> keep staged generation pending; no lost
  index.
- skill retired but old text present -> explicit supersession, do not remove
  user rule.
- auxiliary candidate ID not in library -> discard; no automatic instruction
  install.
- native approval waiting -> stop at user/host decision; no recipe bypass.
