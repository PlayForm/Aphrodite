# Tool schema orientation - before and after

The provider-facing schema, native execution args, execution result, and model
delivery are four different contracts. Do not mix them. All proposed schemas
below are illustrative. The complete source-derived shapes and proposed
alternatives are in [schemas.json](schemas.json).

## 1. Native+ is the initial target

Phase A changes no input schema at all. Default result policy executes only
after native dispatch and finalization. Phase B adds optional delivery controls
to selected schemas only when justified. Existing arguments, backend defaults,
and native validation remain. A model may request full; it cannot force unsafe
ack, select another scope, or bypass approvals.

Before (abbreviated Hermes terminal schema; omitted fields still exist):

```json
{
	"name": "terminal",
	"parameters": {
		"type": "object",
		"properties": {
			"command": { "type": "string" },
			"background": { "type": "boolean", "default": false },
			"timeout": { "type": "integer", "minimum": 1 },
			"workdir": { "type": "string" }
		},
		"required": ["command"]
	}
}
```

After (additive patch to properties, not a replacement of the omitted native
fields):

```json
{
	"view": {
		"type": "string",
		"enum": ["auto", "full", "diff", "ref", "ack"],
		"default": "auto",
		"description": "Model output preference; full returns available native output. Ack only when sufficient."
	}
}
```

Call before: terminal({"command":"cargo check"}). Call after:
terminal({"command":"cargo check","view":"auto"}). Effective native call:
terminal({"command":"cargo check"}). Model receives typed receipt or original.
Host owns the delivery preference, keyed by trusted call identity. Remove it
before native execution validation, not from the durable audit of original model
args. No silent command rewrite; do not override a native handler only to
shorten output.

## 2. File and patch schemas

| Native tool    | Existing fields                                                      | Proposed delivery additions          |
| -------------- | -------------------------------------------------------------------- | ------------------------------------ |
| read_file      | path, offset, limit                                                  | full/signature/imports/exports/tests |
| search_files   | pattern,target,path,file_glob,limit,offset,order,output_mode,context | view; preserve native projections    |
| write_file     | path,content                                                         | view; verified receipt               |
| patch          | path,old_string,new_string,replace_all; dynamic V4A patch            | view; diff or verified receipt       |
| process_manage | action,session_id,data,timeout,offset,acknowledge,limit              | view; preserve pending state         |
| execute_code   | code,reset                                                           | view of final result only            |

Native search already has output_mode=content/files_only/count; use it rather
than add redundant flags. Full read means available page with native
continuation, not a promise of entire file. Signature projection must not
establish native full-file write baseline.

Native patch has a model-family-specific V4A variant. Source:
[Hermes file_tools.py](https://github.com/NousResearch/hermes-agent/blob/30d00825fb4253b34fb568e036f3a33988a9bc9e/tools/file_tools.py#L1259-L1406).
Do not normalize away either shape. For a replacement, use
path/old_string/new_string; for V4A, use patch only with native rules. Reject
ambiguous mixes instead of inventing a precedence. Preserve host support for
existing legacy invocations through compatibility routes.

## 3. Retrieval before and after

Existing retrieve: hash or path, optional query; current path wins when both
present; exact full hash required. Existing search matches preview and type, not
stored bodies. Existing catalog enumerates entries. Sources:
[Aphrodite retrieve](https://github.com/PlayForm/Aphrodite/blob/ffc4916fa50f8f6ae681af5ce846765622ce5aa5/crates/aphrodite-hermes/Source/Schema/Retrieve/Fn.rs),
[search](https://github.com/PlayForm/Aphrodite/blob/ffc4916fa50f8f6ae681af5ce846765622ce5aa5/crates/aphrodite-hermes/Source/Schema/Search/Fn.rs),
[catalog](https://github.com/PlayForm/Aphrodite/blob/ffc4916fa50f8f6ae681af5ce846765622ce5aa5/crates/aphrodite-hermes/Source/Schema/Catalog/Fn.rs).

Before:

```json
{ "hash": "0123456789abcdef", "query": "E0432" }
```

After (proposed additive strict mode):

```json
{
	"hash": "0123456789abcdef",
	"fields": ["diagnostics"],
	"budget": 500,
	"exact": true
}
```

Budget is an estimated model-token ceiling; offset/limit use units of the
selected representation and return an opaque cursor. Use one target in new
strict mode; old path-wins semantics only in explicit legacy mode. Exact
selected field is not the same as exact full original. Never promise full body
when projection/continuation is present.

## 4. Optional five-tool relational profile

Search (discover) -> Read (materialize) -> Apply (mutate) -> Run (execute) ->
State (observe or explicitly manage). Separate operations and conditional
validation:

```json
{
	"domain": "symbol",
	"query": "AphroditeState",
	"path": "crates",
	"fields": ["path", "signature"],
	"limit": 20
}
```

```json
{ "path": "src/lib.rs", "view": "full", "offset": 1, "limit": 50 }
```

```json
{
	"op": "replace",
	"path": "src/lib.rs",
	"old_string": "a()",
	"new_string": "b()",
	"view": "diff"
}
```

```json
{ "kind": "shell", "command": "cargo test", "background": true, "notify": true }
```

```json
{ "domain": "process", "action": "poll", "session_id": "proc_fixture_1" }
```

These names are candidate aliases, not real native Hermes tools.
Web/browser/MCP/user interaction/multimodal/inline tools retain native
interfaces unless equivalence is proven. A generic router is not a sandbox or
approval mechanism. Domain/op-specific host validation is mandatory. A
relational request must go through the native enabled-tools and approval
pipeline; no bare dispatch of arbitrary names. The full shapes are in
schemas.json.

## 5. Code Mode profile

Discover -> Describe -> Execute. Hermes already has tool_search and a deferred
catalog; use existing tools rather than duplicate when adequate. Candidate
discovery aliases discover/describe are only experiments, not current Hermes
tool names. Current execute_code supports the granted subset of web_search,
web_extract, read_file, write_file, search_files, patch, terminal. Do not
advertise arbitrary plugin or process tool access to the kernel.

Example:

```json
{ "query": "read file", "limit": 5 }
```

```json
{ "name": "read_file" }
```

```json
{
	"code": "from hermes_tools import read_file\nr = read_file(path='src/lib.rs')\nprint(r.get('content', ''))"
}
```

No hidden native mutation or arbitrary eval through schema search. On tool
discovery, recheck current grant; stale catalog is not authorization.

## 6. Preserve previous thirteen-to-four CCR proposal

Current
[catalog](https://github.com/PlayForm/Aphrodite/blob/ffc4916fa50f8f6ae681af5ce846765622ce5aa5/crates/aphrodite-hermes/Source/Schema/All/Fn.rs)
has thirteen release-visible schemas, plus dev debug. The following is an
alternative to the five generic tools, not a second simultaneous interface:

| Candidate          | Existing families                                  |
| ------------------ | -------------------------------------------------- |
| aphrodite_retrieve | Retrieve, File, Diff (only where contracts match)  |
| aphrodite_search   | Search, Catalog                                    |
| aphrodite_inspect  | Stats, PrefetchStatus, Smoke                       |
| aphrodite_manage   | Compress, Directive, Reclassify, Prefetch, Rebuild |

Preserve semantic differences and old names as compatibility routes until
tested. Management is deferred and operator-authorized. Smoke/debug are not
unrestricted model operations. Inspect actual handler semantics before merging
File/Diff or Smoke. A catalog size reduction is not itself a token saving;
measure schema tokens, alias failures and retry cost.

Example candidate management call:

```json
{ "op": "prefetch", "hash": "0123456789abcdef" }
```

Do not expose an unconstrained options object that can invoke arbitrary
handlers. Use operation-specific validation and narrow fields; defer this
profile until native tests pass.

## 7. Provider portability

Top-level unions may be stripped by provider sanitizers (documented in current
retrieve schema); no top-level oneOf/anyOf dependency. Conditional rules are
enforced server-side. Unknown properties denied in proposed strict aliases, but
do not tighten native compatibility silently. Tool definitions must preserve
provider-specific dynamic schema transformations. Measure actual rendered tokens
for OpenAI chat/responses, Anthropic, and supported adapters; do not estimate
from tool count alone. See calls.json for positive and negative fixtures.
