# Auto-backgrounding and chain splitting

When deciding whether a tool call blocks the conversation, changing the
backgrounding policy, or debugging segment markers in output.

## Environment note

`/Volumes/CORSAIR/Developer/macOS/Application/PlayForm/Aphrodite` and
`~/Developer/Application/PlayForm/Aphrodite` are the SAME directory (same inode,
shared HEAD on `Development`), so an install run from either path installs the
same tree. The release checkout is a different directory:
`~/Developer/Application/PlayForm/Aphrodite-Release`.

## The switches

- `[compression] poll_worker` (env `APHRODITE_POLL_WORKER`, default **true**) -
  master switch for auto-backgrounding.
- `[compression] poll_worker_all` (env `APHRODITE_POLL_WORKER_ALL`, default
  **false**) - background every non-empty terminal command instead of only the
  known-slow prefix table. Opt-in: backgrounding a command that already finished
  hands the agent a handle to poll for done work.
- `[compression] chain_split` (default **false**), `chain_split_min_segments`
  (2), `chain_split_max_segments` (6).

## Decision path

`pre_tool_call` -> `Runtime::Poll::Should::Entry::Before(command, All)` ->
`Should::Command::Fn(command, All)`:

- absent or blank command -> `None` (no identity to match a poll back to).
- `All = false` -> the prefix table (`cargo`, `npm`, `pnpm`, `make`, `docker`,
  `curl`, `git clone/push/fetch`, `brew`, ...).
- `All = true` -> every non-empty command.

Only `terminal` carries a `command` argument; the `process` tool's schema has
none (list/poll/log/wait/kill/write/submit/close/handoff), so it is never
backgrounded. The `process(action='poll')` exclusion in `PreTool` is
belt-and-braces.

## Composition with chain splitting

One `modify` carries both rewrites; testing backgrounding first would silently
disable splitting.

- chain rewrite (required form): `a && b && c` ->
  `a && { echo __APHRODITE_SEG__ 1>&2; b; } && { echo __APHRODITE_SEG__ 1>&2; c; }`.
  The current `Marked::Command` joins segments with `;`, which drops the
  short-circuit - treat that as a defect, not the contract.
- background: `background=true`, `notify_on_complete=true`

Rules:

- **`&&` must survive the rewrite.** Joining segments with `;` turns `a && b`
  into `a ; b`: the later segment runs after a failure, so a `check && test`
  gate can look green on a red check. Nest each following segment in
  `&& { echo MARK 1>&2; ...; }` so a marker exists only when its segment
  actually ran - and a missing marker is itself the stop signal.
- The background predicate reads the **original** command. Its label is
  model-facing, and the rewritten command carries the mechanism's own vocabulary
  (`__APHRODITE_SEG__`).
- The tool-result path needs its own `Split` plan gated on `ChainSplit`. A
  backgrounded command's output comes back as a `process` poll result, not as
  terminal output, so without that arm the segment markers reach the model raw.
- Split precedes the threshold gate: below-threshold marked output must split,
  not pass through.

## Prove a rewrite without restarting (ctypes probe)

```sh
python3 - << 'PY'
import ctypes, json, os
D = ctypes.CDLL(os.path.expanduser("~/.hermes/aphrodite/binaries/libaphrodite_hermes.dylib"))
D.aphrodite_hermes_call_hook.restype = ctypes.c_void_p
D.aphrodite_hermes_call_hook.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
D.aphrodite_hermes_free_string.argtypes = [ctypes.c_void_p]
payload = json.dumps({"tool_name": "terminal", "args": {"command": "ls -la"}, "session_id": "probe"}).encode()
raw = D.aphrodite_hermes_call_hook(b"pre_tool_call", payload)
print(ctypes.string_at(raw).decode())
D.aphrodite_hermes_free_string(raw)
PY
```

Expected: under `poll_worker_all` a `modify` with `background=true`; under the
prefix table `null` for `ls`. Env overrides let one script cover every mode:
`APHRODITE_POLL_WORKER_ALL=1|0`, `APHRODITE_CHAIN_SPLIT=1|0`.

## Pitfalls

- Do not enable `chain_split` in the live TOML until the new dylib is loaded:
  `auto_reload` applies the value immediately, and the old pre-hook rewrites
  commands whose markers the old transform cannot split.
- `poll_worker_all` trades latency for turns: every command becomes launch +
  poll, plus a completion turn under `notify_on_complete`. It does not make
  `read_file`/`search_files` non-blocking - Hermes' `pre_tool_call` accepts only
  `modify`/`block`/`approve`, and only `terminal`/`process` have a `background`
  argument.
- **Gate backgrounding on the command CLASS, not on "all".** Measured terminal
  traffic is dominated by interactive query pipelines (`grep`, `echo`, `git`,
  `ls`, `sed`, `for`) whose output the next step consumes; only a small minority
  are build/test phases. Blanket backgrounding adds a poll to every query. Split
  only verification-shaped chains and leave pipelines whole - their segments are
  data flow, not independent steps. Measurement recipe:
  `hermes-execution-resilience` -> `references/tool-call-behaviour.md`.
- **Argument normalization that approvals must see belongs in `tool_request`
  middleware, not `pre_tool_call`.** `tool_request` runs before hooks and
  approvals and preserves `original_args`; the four middleware kinds and their
  ordering are mapped in `hermes-provider-plugin-development` ->
  `references/deep-hooks-and-request-middleware.md`.
- Storage is eager: `State.Store.Put` runs inline in `transform_tool_result`
  (in-process LRU, 500 entries / 256 MB). "Lazy" describes retrieval, not
  storage; deferring the put only adds a resolvability race.
