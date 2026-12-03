# Conversational benchmark - Rust driver, real Hermes runtime

## 1. External executable seam

[Hermes stream_json.py](https://github.com/NousResearch/hermes-agent/blob/403e21026342e4fb5856fee10926213e10b9e678/hermes_cli/stream_json.py#L37-L112) documents
hermes chat -q … --format stream-json. Observed events:
system/init (model, session_id), text deltas, tool_use (name/input and optional call ID),
tool_result (name, optional call ID, output, duration_ms, is_error), result (session_id,
exit_code, final text, input/output/total/cache_read/cache_write, duration, optional error).
Each line flushed. Tool output capped to 5000 characters; this is display evidence,
not exact model-visible payload or full native result. IDs optional. Final token counts
may not cover all turns/auxiliary calls; reconcile with independent accounting.
[CLI single query](https://github.com/NousResearch/hermes-agent/blob/403e21026342e4fb5856fee10926213e10b9e678/hermes_cli/cli_single_query.py#L183-L320) can continue
background completion follow-ups and rotate session IDs. Bind current identity; retain
parent/child chain; do not assume one process equals one turn or one request.
[Usage accounting](https://github.com/NousResearch/hermes-agent/blob/403e21026342e4fb5856fee10926213e10b9e678/agent/turn_usage.py#L25-L74) accumulates canonical usage and
queues session deltas including input/output/cache_read/cache_write/reasoning.

Recommended implementation: Rust Command launches installed/pinned Hermes executable,
not Python interpreter or AIAgent import. Probe actual CLI flags/options with pinned
version, prefer query-file/stdin support if available, keep secret arguments off argv.
Use explicit isolated HERMES_HOME, safe backend, controlled workspace and configured
model/provider. Do not pass proposed flags until capability probe confirms them.
A native agent may internally use Python; that is product execution, not benchmark glue.

For multi-turn, use real persistent session or explicit resume by exact ID with
capability probe; distinguish process-per-turn cold restart from same-process session.
Evaluate supported persistent transport (e.g. ACP) for in-process continuity, not
automatic fallback to an imitation. Use actual CLI session persistence for resumed tests.
Never parse human TUI output when machine event contract available. Old versions without
stream-json may use supported session export/state reader if sufficient; otherwise skip
live benchmarking with explanation.

## 2. Fixture contract

Separate ReplayFixture (fixed messages, no dynamic agent) from TaskFixture (inputs,
workspace snapshot, user turns, evaluator, budget, allowed tools, external mock world).
All task workspaces complete, deterministic and content-hashed. Independent scorer
outside agent writable mount. No oracle answers in prompt. Use only synthetic credentials.
Each user turn is supplied at the declared checkpoint, not only first turn. Don't feed
scripted assistant answers to live driver. No task result inferred from agent self-report.

Suggested task families:

- coding: multi-file error abstraction, compile/test oracle and patch constraints.
- exploration: complete proxy-like project, exact architecture facts scored against reference.
- debugging: failing project with hidden regression tests and known initial failure.
- release-flow: synthetic local Git repos and bare remotes, fake branch/tag rules,
  no production push/tag/credentials; score history and protected files.
- compression-aware: large artifacts, exact relevant evidence questions, stale revision,
  selective retrieval, repeated use; neutral prompt for baseline, CCR-specific task as
  separate capability benchmark.
- long context: evolving facts, delayed dependency, multi-turn correction, competing markers.
- programmatic: actual Hermes execute_code multi-call workload; correctness + inference
  count, no attribution of native kernel to Aphrodite.
- web/API: local frozen mock data for reproducibility; separately consented live external task.
- interrupt/approval: scripted safe refusal and controlled cancellation, not real irreversible action.

Only coding workspace exists in inspected tree; others are missing, build them before live
sweep. Preserve original scripted fixture data in replay suite, no pretending complete live tasks.
Use task versions, deterministic seeds, expected artifact digests, scoring rubric version.
Tasks should not require knowledge of Aphrodite for general product comparisons.

## 3. Execution isolation

Each cell gets fresh workspace snapshot, home, plugin copy/artifact, proxy DB, ports,
credential handle, process group, log dir. Mount actual fixture workspace RW, oracle
and tools RO, host/home/repo outside sandbox. Disable network except required provider
and explicitly mocked endpoints, restrict subprocess environment and shell reach.
A prompt/cwd is not a security boundary; after-run audit complements real containment.
No config.yaml or .env symlink to operator home. Generate allowlisted config from explicit
settings; ephemeral credentials minimal scopes, never collected, hidden from tool env
where host supports. Probe effective plugin and exact artifact checksums.
Use local mock provider for deterministic fixture checks, not paid real tasks.

## 4. Independent scoring

Distinguish agent termination, tool success, task success, evidence quality and setup validity.
Rust evaluator invokes allowlisted deterministic checker processes (e.g. cargo test --offline)
inside separate scoring sandbox, reads artifacts and compares expected facts/diffs.
Never execute model-written arbitrary code on operator host. Verify initial fixture fails
where intended; hidden tests must not be writable. For natural-language output use
rubric with exact facts/citations, optional blinded human evaluation or separately billed
judge model; report judge disagreement and price, don't silently replace deterministic checks.
Score success before examining compression variant; preserve rubric and evidence.

Outcomes: Passed, Failed, Partial, TimedOut, Cancelled, InvalidSetup, Unsupported,
InfrastructureError, EvidenceIncomplete. Only eligible attempts count toward declared
task-success denominator; predefine exclusions and report ALL attempts/spend including
invalid/infra. Agent completed=true/exit=0 is not Passed. A tool call being logged
doesn't prove mutation applied. Score actual workspace state and task answers.

## 5. Run process

Spawn proxy(s) with controlled config; wait actual health/version, collect initial snapshot.
Spawn Hermes; concurrently drain stdout JSONL and stderr with bounded line size, write
redacted evidence as received. Use monotonic timings for elapsed and UTC for timestamps.
Track session rotation, tool IDs, incomplete pairs, terminal result, child exit, timeouts.
Collect live samples; stop agent/await flush; snapshot proxy before teardown; collect
session export/DB read-only after flush; run scorer; atomically finalize attempt.
Never fabricate final record on missing terminal result. Distinguish stream text truncated
from exact artifacts. Don't retry effects after ambiguous cancellation.
