# Architecture - one Rust harness, distinct evidence suites

## 1. Separate verification from measurements

| Family | Input | Runs real agent/model? | Measures |
| --- | --- | --- | --- |
| Correctness tests | Fixed inputs, mock provider, deterministic assertions | No | pass/fail, invariants |
| Micro | Corpus and exact stage functions | No | ns/op, throughput, allocations if instrumented |
| Service | Actual binary/FFI + mock or controlled upstream | No by default | latency, concurrency, CPU, RSS, bytes, cache/CCR behavior |
| Replay | Recorded/synthetic paired message sequence | No | mechanism behavior, exact sizes, estimated context |
| Conversational live | Complete tasks, real Hermes, real provider | Yes | independent success, usage, cost, latency, actions |
| Longitudinal live | Multi-turn resumed or persistent sessions | Yes | memory/recall, state continuity, long task cost |
| Analysis/import | Previously collected evidence | No | comparable summaries, uncertainty, reporting |

Do not label a scripted transcript with LLM-looking text as live. Do not use successful
unit tests as benchmark results. A service test can verify a roundtrip before timing;
record correctness separately and invalidate performance claims if contract fails.

## 2. Workspace proposal

One independent Development-only Rust workspace under bench/, with isolated Cargo.lock,
target dir and explicit toolchain. Candidate packages: core (domain/schema), runner
(matrix/process coordination), collector (readers/events/storage), report (aggregation/SVG),
mock (test/service upstream), micro (Criterion), cli (aphrodite-bench). Start with fewer
packages if build overhead warrants; clear ownership matters more than number of crates.
Do not add all bench dependencies to product root workspace. Either exclude bench/
explicitly or establish nested workspace correctly; confirm Cargo resolution.

Conceptual domains, not instructions to relocate files during active ARRT:

```text
bench/
  Cargo.toml, Cargo.lock
  Core/       plan, identity, capability, metric, outcome
  Runner/     matrix, process, sandbox, task, adapter, lifecycle
  Collect/    stream, usage, proxy, session, artifact, ledger, import
  Report/     compare, statistics, export, render
  Suite/      micro, service, replay, conversation, longitudinal
  Fixture/    corpus, protocol, replay, task
  Test/       contracts, integration, collector, security
  results/    generated; ignored
```

Actual file/module names follow current ARRT skills, reverse-ordered relation before
subject, atomic kind-named files/exports, stable Library/Main entry points. No sweeping
renaming directive for other packages. Fixture directories are data, not Rust modules.
Semantic owners: Plan, Cell, Attempt, Version, Capability, Task, Turn, Event, Artifact,
Usage, Observation, Score, Sample, Comparison, Report, Collector, Driver, Adapter.
One independent definition per semantic file; avoid repeating full path in exports.

## 3. Dependency boundaries

Use serde/serde_json, TOML parser, clap, async process/IO (Tokio or existing ecosystem),
reqwest for local HTTP, rusqlite (if needed for read-only collection), Criterion for micro,
strong hashing, tracing, CSV/SVG writing. These are candidates, not selected versions.
Lock, audit and license review dependencies. Rust-only reporting with escaped SVG/HTML
and CSV/JSON; no Python or matplotlib. Optional native tokenizer only when model and
encoding known, otherwise explicit estimate. No new dependency in product release binary.
Use portable process supervision; OS-specific sandbox adapters may invoke existing
container/namespace runtime, not Python scripts.

## 4. CLI proposal

```sh
cargo run --manifest-path bench/Cargo.toml -p aphrodite-bench -- plan --manifest matrix.toml
# explicit execute, not plan:
aphrodite-bench run --manifest matrix.toml --suite conversation --max-spend-usd 5 --confirm-live
aphrodite-bench run --manifest matrix.toml --suite micro
aphrodite-bench run --manifest matrix.toml --suite service
aphrodite-bench run --manifest matrix.toml --suite replay
aphrodite-bench collect --run RUN_ID --resume
aphrodite-bench import --legacy PATH --kind live-v0
aphrodite-bench report --run RUN_ID --format markdown,svg,json,csv
aphrodite-bench compare --left RUN_A --right RUN_B --paired-by task,model,replicate
aphrodite-bench validate --run RUN_ID
aphrodite-bench fixtures verify
```

Proposed commands, not available today. Plan resolves matrix, estimates upper bounds,
validates artifact digests and capabilities, shows skips without model calls. Require
explicit budget and live authorization; offline suites default. Collect/import/report
never initiate model calls. Resume collection is safe; resume execution is a separately
explicit operation with a new attempt or provably resumable session.

## 5. Lifecycle

Plan -> stage -> preflight -> spawn -> stream/measure -> drain -> score -> finalize
-> aggregate. Every transition durable. Unknown state on crash reconciles as incomplete.
Per-cell isolated worker environment and worktree, non-global ports, credentials and
runtime state. No global process-wide config mutation across cells. Run limit, concurrency
limit, provider rate limit, timeouts, spending circuit breaker and cancellation.
Capture final stats before child termination. Cleanup all owned descendants, never
kill an unrelated port owner. No paid retries without budget and explicit policy.

Collectors are shared across live, service, and legacy import, but event sources are
tagged. Never infer a live model's usage from service/replay data. Analyzer is pure:
given same normalized events + report policy -> same result. Preserve raw evidence
only after redaction and subject to retention.
