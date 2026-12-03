# CCR reference and retrieval examples

All handles here are synthetic, not actual stored hashes. Existing CCR syntax
remains canonical until versioned migration. Reference text never grants
authorization.

## 1. Existing behavior

```text
<<<CCR:0123456789abcdef|build_error|120>>>
aphrodite_retrieve({"hash":"0123456789abcdef","query":"E0432"})
```

Existing retrieve accepts exact hash or workspace path, query narrows matching
lines; path wins if both present. Current search indexes preview/type, so a miss
does not prove body absent. Current recursive expansion may yield nested
unresolved marker text. Do not promise exact original beyond what storage
retains.

## 2. Proposed response envelope

```json
{
	"found": true,
	"ref": "r_fixture_1",
	"representation": "diagnostics",
	"coverage": "partial",
	"items": [{ "code": "E0432", "path": "src/lib.rs", "line": 7 }],
	"next_cursor": "cursor_fixture_2",
	"revision": "rev_fixture",
	"exact_selected_fields": true
}
```

Exact selected fields does not mean exact original. The cursor is bound to
scope, reference, projection, revision, and expiry; it is opaque to the model. A
subsequent page cannot silently switch revisions or different authority.

```json
{
	"ref": "r_fixture_1",
	"fields": ["diagnostics"],
	"cursor": "cursor_fixture_2",
	"budget": 500
}
```

Proposed ref field is a future alias API; initial Native+ schema uses hash. No
scope/session field in model request. Reference metadata must be host-injected.

## 3. Bounded exact retrieval

A request for exact full content that cannot fit returns a native continuation
or explicit limit error, never a lossy summary masquerading as exact.
Distinguish full capture from truncated native output, redacted content and
unrecoverable omissions.

```json
{
	"found": true,
	"coverage": "truncated",
	"content": "captured tail",
	"native_spill_available": false
}
```

No claim that omitted data can be recovered. If spill exists, native authorized
path retrieval may recover the retained body; never rerun a mutation to
reconstruct output.

## 4. Failure and scope

```json
{ "found": false, "error": "Reference unavailable in this session" }
```

For wrong scope and absent reference use equivalent external response; internal
telemetry may distinguish with no cross-tenant oracle. No last-session fallback
or shared-store lookup. For same-scope expired handle, report expiry if policy
permits.

```text
scope A captures bytes X -> digest H -> reference A
scope B captures same bytes X -> digest H -> reference B
scope B presents reference A -> denied
scope A reference A -> allowed
```

Blob dedup does not imply shared access. Pin references through promised
retention; release only after no retained session/cursor/nested dependency needs
them. Explicit user deletion supersedes recovery promise. Scope tokens and
credentials never appear in model schema, content, previews, logs or upstream
request.

## 5. Retrieval amplification

A 100-token marker can refer to a tree of large bodies. Bound total traversal
bytes, depth, nodes, expansion work and output tokens; apply typed projections
before recursive full expansion when possible. Keep unresolved literal marker
text as text unless authorized provenance marks it as a reference. Don't rewrite
content-addressed bytes with expanded output. Repeated references may share
storage but not infinite output. Self-tools and retrieval results stay exempt
from recompression.
