# Synthetic tool-use transcripts - before and after

All results are illustrative, abbreviated fixtures. They are NOT captured live
Hermes outputs or exact current JSON contracts. The examples describe what must
be preserved, not a new wire protocol. Each emitted assistant tool call always
receives its matching result.

## 1. Successful formatting check

Before:

```text
assistant -> terminal(command="cargo fmt --check")
tool      -> {"exit_code":0,"error":null,"output":""}
assistant -> Formatting check passed.
```

After Native+:

```text
assistant -> terminal(command="cargo fmt --check")
tool      -> OK | formatting check passed
assistant -> Formatting check passed.
```

No extra verification inference. Do not infer compilation, tests or task
completion. The adapter must not erase hidden warnings or evidence.

## 2. Build failure and targeted recall

```text
BEFORE
assistant -> terminal(command="cargo check")
tool      -> exit 101; long compiler output containing E0432, src/lib.rs:7
assistant -> read_file(path="src/lib.rs")
tool      -> numbered source
assistant -> patch(path="src/lib.rs", old_string="a()", new_string="b()")
tool      -> diff, verification and warnings
assistant -> terminal(command="cargo check")
tool      -> exit 0; build passed

AFTER
assistant -> terminal(command="cargo check", view="auto")
tool      -> ERR 101 | E0432 src/lib.rs:7 | unresolved import | <<<CCR:0123456789abcdef|build_error|120>>>
assistant -> aphrodite_retrieve(hash="0123456789abcdef", fields=["diagnostics"], budget=500)
tool      -> selected diagnostics with coverage, cursor if partial
assistant -> read_file(path="src/lib.rs")
tool      -> exact available page, native tracking
assistant -> patch(path="src/lib.rs", old_string="a()", new_string="b()", view="diff")
tool      -> changed hunk + warnings/verification
assistant -> terminal(command="cargo check", view="auto")
tool      -> OK | cargo check passed
```

If initial diagnostic is sufficient, skip recall entirely. If storage fails,
keep original native result, not a dead marker. Marker hash and size are
synthetic stand-ins.

## 3. Do not suppress successful data

```text
assistant -> terminal(command="printf '42\\n'", view="ack")
tool      -> {"output":"42\n","exit_code":0,"error":null}
```

The explicit ack preference is overridden because stdout is the data. A generic
rule "exit=0 => OK" is incorrect. Likewise grep exit 1 is no match, not
universally a failure.

## 4. Search and exact read

```text
BEFORE
assistant -> search_files(pattern="Parser", path="src")
tool      -> many repeated path/match rows
assistant -> read_file(path="src/parser.rs", offset=1, limit=80)
tool      -> source lines

AFTER
assistant -> search_files(pattern="Parser", path="src", output_mode="files_only")
tool      -> 2 paths, coverage/continuation
assistant -> read_file(path="src/parser.rs", offset=1, limit=80)
tool      -> exact native page
```

Already available native projection first. A future symbol query may return only
signatures, but must not count as a full-file read. If native result is a
duplicate-read stub after a masked result, retrieve saved evidence rather than
repeatedly trigger read guard.

## 5. Mutation and verification

```text
assistant -> write_file(path="scratch.txt", content="hello\n")
tool      -> OK | written; native hash verification true
```

Do not reread merely to repeat native verification. If syntax warning, partial
write or read-before-write refusal occurs, include it; no ack. An interrupted
mutation may have applied partially. Inspect current state before any new
mutation, do not automatically retry.

## 6. Background execution

```text
assistant -> terminal(command="cargo test", background=true, notify=true)
tool      -> PENDING | process session_id=proc_fixture_1
assistant -> process_manage(action="poll", session_id="proc_fixture_1")
tool      -> RUNNING | new output: Compiling demo
assistant -> process_manage(action="wait", session_id="proc_fixture_1", timeout=30)
tool      -> EXITED | exit 0 | test summary and native verification
```

Process session_id is not conversation identity. A timeout does not establish
exit. Poll delta is not necessarily complete log. Do not rerun or kill without
user/task authority. A terminal command auto-converted to background by Hermes
must preserve its native handle.

## 7. Programmatic audience

```python
from hermes_tools import terminal
r = terminal(command="printf '42'")
assert r["exit_code"] == 0
assert r["output"] == "42"
print(r["output"])
```

Before and after, the inner result is the native mapping decoded from original
JSON. Only execute_code's final output is a model observation. Do not replace
inner results with CCR or change synchronous calls to background. Nested tool
errors remain visible.

## 8. Multi-step dataflow

```text
BEFORE: LLM -> build -> raw log -> LLM -> search -> raw matches -> LLM -> read -> LLM
AFTER:  LLM -> execute_code(build, parse, bounded reads) -> projected diagnostics/snippets -> LLM
FUTURE: LLM -> run graph -> ref A -> select locations -> ref B -> read -> emit evidence -> LLM
```

Fewer inference steps are the principal opportunity, not just fewer result
characters. Do not collapse a decision requiring reasoning/approval into a
deterministic graph.

## 9. Provider pairing

```json
[
	{
		"role": "assistant",
		"content": null,
		"tool_calls": [
			{
				"id": "call_a",
				"type": "function",
				"function": {
					"name": "terminal",
					"arguments": "{\"command\":\"cargo check\"}"
				}
			},
			{
				"id": "call_b",
				"type": "function",
				"function": {
					"name": "terminal",
					"arguments": "{\"command\":\"cargo fmt --check\"}"
				}
			}
		]
	},
	{
		"role": "tool",
		"tool_call_id": "call_a",
		"content": "OK | cargo check passed"
	},
	{
		"role": "tool",
		"tool_call_id": "call_b",
		"content": "OK | formatting check passed"
	}
]
```

No missing response. Never reuse IDs or synthesize success for a call that was
never executed. For historical selection keep the whole call group; remove whole
obsolete groups only after dependency and provider validation. Do not mutate the
persisted transcript.

## 10. Negative examples

```text
BLOCKED: approval required           -> preserve pending or denial
PARTIAL: mutation interrupted        -> preserve effect ambiguity
UNKNOWN: unrecognized JSON envelope  -> pass through
UNKNOWN: identity absent             -> pass through, no scoped reference
MISS: ref expired                    -> report expiry; no cross-scope lookup
MCP isError=true                     -> preserve error and structured content
Multimodal output                    -> preserve native blocks
```

[observations.json](observations.json) contains 39 examples including these,
with native args, synthetic input result, proposed observation and reason.
