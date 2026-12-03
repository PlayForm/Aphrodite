# Kanban tool-call behaviour - observed study

Date: 2026-12-03. Status: **observation only**. No runtime change is proposed as
authorized here; the tuning section is a recommendation set, not a plan of record.

## Question

Do the kanban workers actually write the long terminal calls we designed the
normalizer / chain-split / auto-background features for? And which of those
features would help, which would add work?

## Population and method

Ten kanban worker sessions, one per card, taken from the Hermes session store
(`~/.hermes/state.db`, opened read-only):

`R0 R1 R2 R3 R4 A1 A2 A3 A4 A5` (latest run of each card; A5 was still running
when the snapshot was taken, so its numbers are partial).

Excluded: the author's own session ("Make all loading lazy") and the "Kanban
progress check" monitor session - neither is a card worker.

Totals: **1,096 tool calls, 819 assistant turns, 241 terminal calls, 1,097 tool
results (1.90 MB)**.

Method: assistant messages carry OpenAI-shaped `tool_calls` JSON; tool results
are `role='tool'` messages. A command's _segments_ are its `&&` / `||` / `;`
parts. A command is _verification-shaped_ when every segment is a known
build/test phase (`cargo`, `npm`, `pnpm`, `make`, `docker`, `git push`, `go
test`, `pytest`, `uv `, `npx`, ...) or a `cd`/`echo` prologue. Exit codes are
read from the tool result JSON (`"exit_code": N`).

## Headline numbers

| Metric                            | Value                                    |
| --------------------------------- | ---------------------------------------- |
| Tool calls / turns                | 1,096 / 819 (1.34 calls per turn)        |
| Terminal calls                    | 241 (22% of calls)                       |
| Starts with `cd `                 | 222 (92%)                                |
| Contains `&&` or `\|\|`           | 225 (93%)                                |
| Contains `;`                      | 218 (90%)                                |
| Exit ceremony (`echo EXIT`, `$?`) | 114 (47%)                                |
| `workdir` argument used           | 0 (0%)                                   |
| `background=true`                 | 31 (13%)                                 |
| Distinct commands                 | 241 of 241 (no exact repeats)            |
| Average / max command length      | 329 / 1,404 chars                        |
| Segments per call (median)        | 5                                        |
| Calls with 7+ segments            | 76                                       |
| Multi-line scripts                | 2 (1%)                                   |
| Verification-shaped chains        | 31 (13%)                                 |
| Non-zero exit codes               | 3 of 151 observed (2%)                   |
| `execute_code` calls              | 113 (avg 788 chars of Python, max 8,847) |
| Results > 256 B (compressed)      | 528 of 1,097 (48%)                       |
| Results > 4 KB                    | 112                                      |
| Wall clock per card               | 9-31 min, 3.4-9.4 calls/min              |

## What the model actually did

**Tool mix.** `tool_call` 278, `read_file` 273, `terminal` 241,
`execute_code` 113, `patch` 91, `write_file` 61, `kanban_show` 13,
`kanban_complete` 9, `search_files` 6, `kanban_comment` 5, `tool_describe` 2,
`tool_search` 1, `skill_manage` 1, `memory` 1, `skill_view` 1.

Two facts stand out. The deferred catalog (`tool_call` + `tool_describe` +
`tool_search` = 279) is the **dominant interface** - tool virtualization is
already how this model works. And `execute_code` is used heavily for
multi-step Python: the model already has, and uses, a procedural execution
channel.

**Terminal anatomy.** The canonical call is

```
cd /Volumes/CORSAIR/.../Aphrodite && { echo "=== section ==="; grep ... | sort | uniq -c; echo "=== next ==="; ... }
```

A `cd` prologue (92%), a chain (93%), often an exit echo (47%), and a
`workdir` argument never (0%). The chains are mostly **data pipelines**, not
verification sequences: the first token after the `cd` is `cargo` 37 times,
`grep` 35, `echo` 33, `git` 18, `sleep` 14, `bash` 11, a scratch-variable
assignment 10, `ls` 9, `for` 7, `cat` 6, `find` 6, `sed` 5, `python3` 5.

**Segments.** 2:20, 3:52, 4:45, 5:34, 6:14, 7:15, 8:7, 9+:54. Median 5; 165 of
241 are at or below the 6-segment cap. The long chains are real, but they are
pipelines whose intermediate data must flow from one segment to the next.

**Multi-line scripts.** 2 of 241 commands use newlines as separators
(`cd X` on its own line, then `FILES=...`). Both ran with exit 0. They matter
only because a `cd` prologue can end in a newline, not just `&&` or `;`; the
hoist must accept all three separators.

**Failures are rare.** 146 clean exits, one `1`, one `2`, one `124` (the
foreground timeout). The model is not thrashing; it is querying.

**Backgrounding is already targeted.** All 31 `background=true` calls are
`cargo check`/`test` verifications - exactly the verification-shaped set. The
model backgrounds the slow phases itself.

**The one real anti-pattern.** 15 commands contain `sleep 40..100; tail -N
<log>` - all in R3, after a backgrounded build. The model backgrounds, then
blocks in a sleep to wait for the log, instead of polling the handle. That is
the behaviour `notify_on_complete` is supposed to replace.

## Evaluation of the four proposals

| Proposal                              | Observed effect                                                                                                                                                                                                                  | Verdict                                                                                                                |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Hoist `cd X &&` to `workdir`          | 222 of 241 calls (92%) lose one segment and the `cd` failure mode; zero semantic change; `workdir` is validated and refused when wrong. Two commands use a newline as the separator, so the hoist must accept `&&`, `;` and `\n` | **Do it.** Highest value, lowest risk.                                                                                 |
| Strip trailing `; echo EXIT:$?`       | 111 of 238 (47%) carry an exit echo, but many write the code to a file (`echo "FMT_APPLY:$?" > .hermes/tmp/...`) as a receipt for a later step - those are not ceremony                                                          | **Do it, narrowly.** Only a trailing bare `echo EXIT:$?`; never a redirect into a file.                                |
| Split chains into per-segment markers | Median chain is a 4-segment pipeline; 75 calls have 7+ segments; only 31 (13%) are verification-shaped. Splitting a pipeline yields N markers the model must all retrieve to rebuild one table - strictly more work              | **Narrow it.** Split only verification-shaped chains, and preserve `&&` (the current `;` join destroys short-circuit). |
| Background every terminal call        | 87% of terminal calls are interactive queries whose output the model needs for the next step; 13% are already backgrounded by the model itself                                                                                   | **Do not.** Gate on command class (verification-shaped), not on "all".                                                 |

## Tuning recommendations, in evidence order

1. **`cd` -> `workdir` in `tool_request` middleware.** 92% coverage, no semantic
   change, and the approval/repo guards then see the directory the command
   actually runs in. Accept all three prologue separators (`&&`, `;`, newline);
   a `cd` line followed by a newline is still a prologue.
2. **Narrow the exit-echo strip to a trailing bare `echo EXIT:$?`.** Leave
   `echo ... > file` receipts alone; they are data the workflow consumes.
3. **Classify before splitting.** Split only when every segment is a
   verification phase (the 31-call population). For pipelines, keep the command
   whole and let the result be one marker.
4. **Preserve `&&` when splitting.** `a && { echo MARK 1>&2; b; }` - a marker
   appears only if its segment ran, and a missing marker is the failure signal.
5. **Background by class, not by blanket.** The 31 verification-shaped calls are
   the correct population; the other 207 want their output in the same turn.
6. **Kill the sleep-after-background pattern.** One directive line plus
   `notify_on_complete` already being set: a backgrounded command must be polled
   or awaited, never slept on. 15 occurrences in one card is a teaching target.
7. **Do not add tool surface.** The model already routes 279 calls through the
   deferred catalog and 113 through `execute_code`. Virtualization works; extend
   the catalog rather than adding tools or a new `run` tool.
8. **Keep section-header echoes.** 33 calls start with `echo "=== ... ==="`;
   those labels are how the model reads its own multi-part output. They are not
   ceremony.

## What would change the verdict

Re-run `collect.py` after each transform and compare four numbers per completed
card: terminal calls, poll cycles, ceremony bytes per command, and repeated
commands. The transforms are correct if ceremony bytes fall while calls stay
flat. If poll cycles appear on query commands, backgrounding is over-applied.
If the same command is re-run, the rewrite is invisible to the model and needs
a receipt.

## Reproduction - exact steps

The whole study is one read-only script; no state is written.

```sh
cd /Volumes/CORSAIR/Developer/macOS/Application/PlayForm/Aphrodite
python3 .hermes/notes/tool-call-behaviour/repro/collect.py
```

Options:

```sh
# one card only
python3 .hermes/notes/tool-call-behaviour/repro/collect.py --sessions A4
# a different store
python3 .hermes/notes/tool-call-behaviour/repro/collect.py --db /path/to/state.db
```

What the script does, in order:

1. Opens `~/.hermes/state.db` with `file:...?mode=ro` (SQLite read-only URI).
2. Selects, per card tag, the newest session whose `title LIKE '<tag> %'`.
3. Parses `messages.tool_calls` (assistant) into `(name, args)` pairs and joins
   `messages` rows with `role='tool'` for results.
4. Computes the tool mix, terminal anatomy, segment distribution, first-token
   distribution, exit codes, command classes (background / sleep / verification
   shaped), `execute_code` sizes, result sizes, and per-card wall clock.
5. Prints the tables shown above. The script's definitions of _segment_,
   _exit ceremony_ and _verification-shaped_ are the three heuristics the
   conclusions rest on; they are at the top of the file and should be changed
   deliberately, not casually.

Snapshot note: the numbers above were taken while A5 was running, so A5's rows
are a lower bound; the script prints live numbers that move as the card
progresses. A4 had finished and A5 had started by 21:25 local. Re-run
`collect.py` for the current population before quoting a number in a decision.
