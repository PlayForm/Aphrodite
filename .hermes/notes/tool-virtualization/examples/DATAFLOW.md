# Programmatic and relational execution examples

## 1. Native execute_code: bounded source inspection

This is a real Hermes-style code cell using inspected allowed tools. It has not
been run against Hermes; paths are illustrative. In current Hermes the sandbox
allowlist includes
read_file/search_files/terminal/write_file/patch/web_search/web_extract,
intersected with the session grant. Use only granted operations. Do not import
arbitrary plugin tools.

```python
from hermes_tools import read_file

paths = ["src/lib.rs", "src/parser.rs"]
for path in paths:
    result = read_file(path=path, offset=1, limit=80)
    if result.get("error"):
        print(path, "ERROR", result["error"])
        continue
    content = result.get("content")
    if not isinstance(content, str):
        print(path, "UNEXPECTED_RESULT")
        continue
    selected = [line for line in content.splitlines()
                if "pub fn " in line or "pub struct " in line]
    print(path, *selected[:10], sep="\n")
    if result.get("truncated"):
        print("partial; next_offset =", result.get("next_offset"))
```

This simplistic filter is not a Rust parser and misses multiline/cfg/macro
definitions. It does not establish full-file coverage or safely authorize edits.
For real source relations use parser/compiler-derived index; for needed source,
return the actual page.

## 2. Native execute_code: compiler JSON diagnostics

```python
import json
from hermes_tools import terminal, read_file

r = terminal(command="cargo check --message-format=json")
if r.get("error") or r.get("exit_code") is None:
    print("UNKNOWN", r)
else:
    print("exit", r["exit_code"])
    locations = []
    unparsed = 0
    for line in r.get("output", "").splitlines():
        try:
            event = json.loads(line)
        except (ValueError, TypeError):
            unparsed += 1
            if unparsed <= 5:
                print("non-json:", line[:250])
            continue
        if not isinstance(event, dict) or event.get("reason") != "compiler-message":
            continue
        msg = event.get("message", {})
        if msg.get("level") not in {"error", "warning"}:
            continue
        for span in msg.get("spans", []):
            if span.get("is_primary"):
                locations.append((span.get("file_name"), span.get("line_start"),
                                  msg.get("level"), msg.get("message")))
    if r.get("exit_code") != 0 and not locations:
        print("No structured diagnostic parsed; inspect native output.")
        print(r.get("output", "")[-1500:])
    if r.get("full_output_path") or r.get("truncation_note"):
        print("Native output may be incomplete; use authorized spill retrieval.")
    for path, line, level, msg in locations[:10]:
        print(level, path, line, msg)
        # Example workspace only: never treat arbitrary compiler path as authority.
        if isinstance(path, str) and path.startswith("src/") and ".." not in path.split("/") and isinstance(line, int):
            page = read_file(path=path, offset=max(1, line - 2), limit=5)
            if page.get("error"):
                print("read error:", page["error"])
            else:
                print(page.get("content", "no content"))
    print("diagnostics seen:", len(locations), "unparsed lines:", unparsed)
```

Not a complete compiler parser. Native tool truncation or shell stderr may omit
events; preserve this uncertainty. A source location is untrusted data; rely on
native file authorization, not the example prefix check. Do not re-run the build
solely to recover a spill. No mutation occurs in this example.

## 3. Persistent kernel

Cell A:

```python
from hermes_tools import read_file
page = read_file(path="src/lib.rs", offset=1, limit=80)
print("loaded", len(page.get("content", "")), "characters")
```

Cell B:

```python
if "page" not in globals():
    print("kernel state unavailable; recover source via authorized read")
else:
    print(page.get("content", ""))
```

Kernel persistence is not guaranteed after interruption, timeout or remote
fallback. CCR durable refs could bridge kernel lifetime, but retrieval tools are
not currently in the sandbox allowlist; adding them requires an explicit scoped
grant and runtime change.

## 4. Proposed declarative execution graph

```json
{
	"steps": [
		{
			"id": "build",
			"tool": "terminal",
			"args": { "command": "cargo check --message-format=json" }
		},
		{
			"id": "diag",
			"op": "project",
			"from": "build",
			"fields": ["diagnostics.locations"]
		},
		{ "id": "paths", "op": "distinct", "from": "diag", "fields": ["path"] },
		{ "id": "sample", "op": "limit", "from": "paths", "count": 10 }
	],
	"emit": ["diag", "sample"]
}
```

Graph is a proposal, not current API. No dynamic eval, no shell interpolation
from untrusted data, no authority expansion. Use typed selectors and validated
reference resolution. Terminal still passes native guardrails. If the first step
fails, the graph can extract diagnostics, but cannot infer or apply a fix.
Explicit terminal status and partial coverage must survive the projection. Bound
fanout, work, bytes, tokens, depth and cursor. Cycle detection and deterministic
ordering required.

## 5. Reference joins

```json
{ "ref": "r_fixture_1", "fields": ["diagnostics.locations"], "budget": 500 }
```

```json
{
	"op": "join",
	"left": "r_fixture_1",
	"right": "r_fixture_2",
	"on": ["path", "revision"],
	"fields": ["diagnostic", "signature"]
}
```

Join only within same trusted authority and compatible revision. If revision
mismatches, return stale/partial rather than silently join stale evidence. No
arbitrary SQL.

## 6. Source relation orientation after ARRT

```text
search(domain=symbol, query=ToolResult)
 -> candidates: relation, signature, file, revision
read(path=chosen, view=signature)
 -> signature + exact source range
read(path=chosen, view=full)
 -> implementation, native tracking
search(domain=symbol, query=UsedBy(ToolResult))
 -> indexed incoming edges + cfg/features + revision
```

UsedBy syntax is illustrative, not supported. Index actual module/export/import
and compiler facts; don't infer dependency from filename. Namespace tree can
supply orientation before reading implementation. Never rename files according
to this example.
