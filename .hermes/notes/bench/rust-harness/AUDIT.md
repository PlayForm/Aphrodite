# Audit - current benchmark and verification surfaces

Observed at the pinned parent revision. Findings identify source risks, not reproduced
runtime failures. Older notes describe different releases; never silently equate them.

## 1. Inventory and ownership

| Current path | Actual role | Target |
| --- | --- | --- |
| bench/corpus/gen_corpus.py, metadata.json, payloads | Deterministic corpus | Rust fixture generator, immutable input manifests |
| bench/corpus/verify_labels.py | Classifier correctness | Rust tests against actual classifier, not timing |
| bench/compression/benches/stages.rs | Criterion stage timing | Rust micro suite; update API after ARRT |
| bench/compression/tests/crash_regression.rs | Panic/byte-roundtrip correctness | Regression tests, not benchmark |
| bench/compression/src/lib.rs | Shared stage invocation | Rust adapter, inspect stale exports |
| bench/conversational/fixtures/*.py | Scripted messages | Versioned replay JSON/JSONL and separate live tasks |
| bench/conversational/harness/*.py | Synthetic replay + proxy plumbing | Rust replay and process/service adapter |
| bench/conversational/live/*.py | Real AIAgent driver | Rust external Hermes driver, collector and scorer |
| bench/conversational/visualize/*.py | Run charts | Rust report/render |
| harness.py, conversations.py, live_runner.py, visualize.py | Compatibility shims | Remove after consumer migration |
| bench/conversational/run_all.sh | Orchestration | Rust CLI, optional trivial shell forwarding |
| bench/proxy/bench_proxy.py, bench_proxy.sh, bench.toml | HTTP service latency/ratio/roundtrip | Rust service benchmark + separate contract tests |
| bench/agents/mock_upstream.py, wire_compat.py | Mock HTTP wire compatibility | Rust integration-test fixture server and protocol tests |
| bench/poll-worker.py | Real session launch + metrics/DB sampling | Rust shared live driver and collector |
| Maintain/scripts/bench/benchmark-eval.py | Static estimated + corpus analysis | Rust replay/report; label estimates |
| Maintain/scripts/bench/benchmark-report.py | Real binary endpoint timing, JSON | Rust service suite and report |
| crates/aphrodite/examples/bench_01..05*.rs | Corpus, threshold, retrieve, EMA, type coverage | Audit: migrate correctness/examples/timing to respective owners |
| .hermes/notes/bench, skills, docs | Historical evidence and workflow | Preserve evidence; update active references only at cutover |
| tests/*.py, Maintain/tests/*.py | Plugin/FFI/runtime tests | Keep; not benchmark harnesses |
| bench/corpus/code_python.py | Source-language payload | Keep bytes as data; never execute |

Root workspace currently lists two product crates; bench/compression has its own empty
workspace and path dependencies. Product release builds should remain independent of
benchmark dependencies. Existing bench README says not wired into CI; verify actual
workflows and release gates before cutover, not just README assertion.

## 2. Concrete issues

### A. Misleading scenario identity

[Replay scenarios](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/harness/scenarios.py#L18-L55) call
baseline direct API/no CCR, full both proxies, hermes_proxy cache only, proxy_api token
only. [Live CLI](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/live/cli.py#L85-L239) maps full to FULL
and baseline/off both to BASELINE. Here baseline is plugin-only, off is no plugin.
It computes a scenarios list from --scenario but then iterates variant_scenario only.
A requested scenario can therefore be ignored. Names alone cannot establish treatment.
New typed topology and actual effective routing/loaded-plugin evidence are mandatory.

### B. Replay is not conversational benchmarking

[Runner](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/harness/runner.py#L55-L215) appends prewritten
assistant/tool messages; hardcodes 4096 characters and 128k context * 45%; counts prompt
tokens after user/tool messages as well as before scripted assistant messages. It calls
/ccr/create with text hint, constructs a marker using compressed_size in the size slot,
and creates a synthetic middle-message notice without a real retrievable payload.
This is a deterministic model of a mechanism, not actual inference usage or a proof of
current context offload. Char length is not byte length. Removing arbitrary slices can
split tool-call/result groups. Replay metrics must be clearly separated from actual
provider calls, actual marker grammar and task-success claims.

[Token estimator](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/harness/tokens.py) uses cl100k_base or
len(text)//4. It does not establish model-specific tokenization, provider billing, or
serialized tool schema overhead. Never mix estimates with billed usage.

### C. Live token accounting and proxy collection

[Live stats](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/live/stats.py#L29-L40) returns the FIRST
usage-bearing message. This may omit later requests, retries, subagents or auxiliary
calls. [Live scenario](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/live/scenario.py#L55-L140) stops all
proxies in finally before collecting /stats. [Proxy manager](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/harness/proxy_manager.py#L85-L114)
returns empty objects for failed stats; scenario then defaults counts to zero. Missing
measurement is not zero. Capture initial/during/final snapshots before teardown, mark
gaps, and distinguish per-listener and plugin-inline data. Finalize only after evidence
flush. A real request ledger or reconciled session totals is needed.

[Proxy manager](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/harness/proxy_manager.py#L19-L83) uses
provider module globals rather than a cell's effective override, fixed ports, TCP readiness,
and a shared run-level DB path deleted at start. It passes credential via argv as well
as env. A listening socket is not proof of correct binary, backend, routing, or plugin.
Explicit per-cell env, config, DB and health/version checks; no credentials on command
line. Port collisions must fail/retry safely and never attach to unrelated production.

### D. Incomplete fixtures and containment

[Task staging](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/live/task_prompt.py) uses only the first
user message, and empty scaffold for four of five task workspaces. Tree confirms only
coding_task workspace present. Agent completion flag is not an independent evaluator.
A prompt and cwd are not a security sandbox. Historical
[September run record](../BENCH-SESSION-2026-09-23.md) reports read escapes and a
silent plugin-disabled run. Preserve those negative results.
New task fixtures must be complete, immutable and scored against an isolated oracle;
missing fixture -> InvalidSetup, never score as successful task. Use OS/container
containment, isolated profile/process and read-only mounts, no real repo credentials.
Read-only symlinks are not read-only permissions. Existing live agent stages runtime
copies and config/.env symlinks, with plugin absence allowed to degrade to off.
Require actual verified loaded build and explicit authorized credential transfer.

### E. Reporting fragmentation

[Visualizer loader](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/conversational/visualize/results.py) locates
scenario/conversation/summary.json and turns; live result paths use variant/conversation
and result.json. This needs compatibility adapters and explicit artifact kind rather
than guessing. [Eval](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/Maintain/scripts/bench/benchmark-eval.py) has static
marker estimates, [Report](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/Maintain/scripts/bench/benchmark-report.py) measures
endpoint timings and consumes eval module. [Poll worker](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/poll-worker.py)
samples fixed production-default endpoints/DB; shared counters cannot uniquely attribute
parallel sessions without identity. Build a single Rust collection and report engine,
not another independent JSON shape for each driver.

### F. Tests mixed into benchmarks

[Compression README](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/compression/README.md) describes criterion plus
crash-regression tests. [Stage bench](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/compression/benches/stages.rs) times
classify, stage2, structure, marker, resolve, store and pathological stage sets.
[Wire harness](https://github.com/PlayForm/Aphrodite/blob/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb/bench/agents/README.md) validates protocols against a mock
upstream. Separate correctness tests (assert invariants, no statistical performance
claims) from timed suites; reuse fixtures and Rust mock server without mixing results.
Corpus label verification must call the actual vendored Rust engine, not a pure-Python
detector or heuristic presented as the product. Verify consumed APIs against completed
ARRT tree; docs mention historical module names and version 1.4.3.

## 3. What to preserve

- Historical transcripts/results, schema version, fixture metadata, run IDs and negative runs.
- Criterion comparability where measurement operation is equivalent; otherwise label a break.
- Existing task ideas, formal success-parity methodology, content types and wire dialects.
- Real Hermes behavior, native authorization, provider accounting semantics.
- Separate binary and plugin release identities and submodule pin provenance.
- Existing Python production/loader and test/codegen infrastructure are out of scope.
