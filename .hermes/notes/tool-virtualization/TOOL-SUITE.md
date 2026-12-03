# Proposed tool suite - minimum sufficient observation

Status: experiments after renaming; not a new default or an active skill.

## 1. Profiles

Compare three profiles rather than commit immediately to fewer tools:

- Native+: existing Hermes schemas and dispatch, compact result policy only.
- Relational: optional search/read/apply/run/state views, retaining native tool
  names as compatibility routes. Use typed discriminated unions; avoid an
  untyped universal call function where models lose field validation.
- Code Mode: native search/describe plus execute_code for deterministic
  workflows, with explicit escape to direct tools for model reasoning, approval,
  multimodal, and user interaction.

Start Native+. Use Hermes tool search for rare plugin/MCP schemas. Defer
management and debug tools instead of exposing thirteen Aphrodite tools on every
request. Keep retrieval available whenever markers can be issued. Measure actual
schema tokens, tool-choice errors and retries.

## 2. Per-tool proposals

| Tool or family       | Model default                                          | Must preserve                                              |
| -------------------- | ------------------------------------------------------ | ---------------------------------------------------------- |
| terminal             | command-specific receipt, diagnostics, reference       | exit status, signal, cwd, evidence, approval, spill        |
| process              | state transition and new output                        | process ID, pending state, cursor, exit                    |
| read_file            | native exact page initially; explicit projection later | content coverage, version, line numbers, continuation      |
| search_files         | grouped path/range/matches or count                    | total vs returned, pagination, ordering                    |
| write_file / patch   | verified change receipt                                | partial mutation, LSP warnings, changed paths, errors      |
| execute_code         | final explicitly printed projection                    | native status, tool errors, traceback, kernel reset, spill |
| web search / extract | source index and selected excerpts                     | source URLs, dates, evidence, pagination                   |
| browser              | actionable state/delta                                 | element identity, navigation, errors, images when needed   |
| skill_view / memory  | native initially                                       | safety rules, actual mutation, dedup behavior              |
| delegate_task        | findings and evidence references                       | unresolved scope, child failure/interrupt, permissions     |
| session_search       | scoped matches                                         | session identity and authorization                         |
| todo                 | delta where contract allows                            | remaining work and failed mutation                         |
| MCP / connectors     | output-schema-aware projection                         | isError, structured content, consent, resource links       |

Agent-loop and multimodal tools remain native until proven compatible. Do not
override tools merely to shorten results. Use the existing transform seam.
Override only when a changed input contract is necessary and operator consent,
scope, manifest and lifecycle tests pass. Preserve native permission and
availability checks, toolset, schema validation, approval and read-before-write
tracking.

## 3. Output selector

Optional view on supported model-facing tools: auto, full, diff, ref, ack. Add
projection fields only where useful. For example, search may request path/count,
a read may request signature/imports/body, and terminal may request diagnostics.
These are delivery controls, not arguments sent to native shell/file backends. A
request middleware may translate only after validation; do not mutate a command
in execution middleware after approval. Never trust a model-supplied audience or
scope.

Command families: cargo check/build/clippy -> exit, diagnostic code/location,
warnings; cargo test -> counts and failure excerpts; fmt check -> changed paths;
git status -> branch and changed paths; git diff -> hunks/stat; git fetch/push
-> destination and result. Do not interpret every nonzero exit as a failure
(e.g. grep no match); preserve native exit semantics. Handle chained pipelines,
stderr, interruption, background process, nonstandard output and unknown
commands conservatively. Do not suppress successful stdout when it is the
requested data (cat, query, test golden output, command substitution).

## 4. Programmatic fusion and dataflow

Hermes
[execute_code](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/code_execution_tool.py)
already provides an authenticated bounded RPC and persistent kernel. Its current
schema describes five-minute/50-call limits and stdout spilling. Use this rather
than implement another unrestricted interpreter. Native sandbox tool allowlist
is not an arbitrary plugin dispatch grant. Empty grant means no tools, not all
tools.

Example: run cargo check; parse JSON diagnostics in program; collect unique
source paths; read bounded relevant regions; print diagnostic locations and
snippets. Intermediate results remain program data. Preserve exact native JSON
for the program; compact final execute_code result. A nested tool failure must
be surfaced even if a script exits zero. Do not auto-background nested
synchronous terminal calls.

Future optional dataflow: bind stored references, select typed fields, join,
distinct, group, count, limit, diff, resolve. A downstream call consumes a
trusted resolved projection, not arbitrary text interpolated into shell or SQL.
Resolve before authorization where needed to validate effective args. Use
parameterized typed data, bounded fanout and no arbitrary expression evaluation.
Each operation retains the native tool's approvals.

A possible declarative graph (proposal, not executable API):

```json
{
	"steps": [
		{
			"id": "build",
			"tool": "terminal",
			"args": { "command": "cargo check --message-format=json" }
		},
		{
			"id": "locations",
			"op": "project",
			"from": "build",
			"fields": ["diagnostics.locations"]
		},
		{ "id": "unique", "op": "distinct", "from": "locations" }
	],
	"emit": ["unique"]
}
```

Only compose operations when dependencies are deterministic. For ambiguous
interpretation, user consent, irreversible action, or a failure requiring
judgment, stop at a model-visible decision boundary. Do not fuse dependent
mutations without step-specific authorization. Use native execute_code first; a
new graph interface must beat it in cost and correctness.

## 5. Schema strategy

Keep descriptions concise but retain argument constraints, examples for easily
confused operations, capability boundaries and error/continuation semantics.
Group stable tools by semantic domain, defer low-frequency management
operations, and preserve native dynamic schema rewriting and per-session grants.
Avoid hidden tool invocation through unrestricted registry dispatch. Test that
disabled tools cannot be called by aliases, generic bridges, nested code,
retrieved references, or stale schemas. Pin schema version for deterministic
benchmarks. Do not force all providers into one wire representation.
