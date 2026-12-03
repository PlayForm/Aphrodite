# Migration plan - no Python benchmark harness after parity

Status: proposed, independent Development line. No current harness deletion until gate M7.
The active ARRT renaming pass may change product paths; coordinate at stable public APIs.
Use separate commits/PRs; Development only, no release/version/submodule pointer change.

## M0 - inventory and freeze

Record current branch, legacy run schemas, all Python entrypoints/importers, CI/package/
docs/skills references and historical result locations. Query release artifact inventory
and supported Hermes versions. Verify actual toolchain and branch ceremony exclusions.
Copy anonymized fixtures and legacy outputs as golden data with digests, no secret logs.
Record historical flaws and compatibility labels, no false parity requirement for broken metrics.

## M1 - core and fixtures

Independent Rust bench workspace, typed manifest/plan/cell IDs, validated TOML, data fixture
schemas, deterministic generator and classifier verification tests. Convert five Python
script fixtures into immutable data; preserve original bytes/turn identities and label
synthetic. Complete all five live workspace fixtures plus hidden scorer. Test UTF-8/NUL,
literal marker, invalid JSONL, path escape, malformed config. Existing Python language
corpus remains data. Audit old Rust example APIs post-ARRT.

## M2 - process and service infrastructure

Rust owned child/process supervision, sandbox adapter, per-cell home/config, capability
probes, version selection and mock upstream. Rust integration tests for wire dialect,
SSE and tool args. Service bench separately times real binary endpoints, fresh state,
latency percentiles, before/after metrics, output/retrieve correctness. Compare legacy
proxy report for equivalent measurements; changed semantics explicitly break series.
Criterion micro suite updated, crash tests moved to verification owner. No Python
dependency needed for offline suite.

## M3 - event collector and legacy import

Durable JSONL ledger, typed source adapters, streaming parser, sample collector, native
usage/session readers, checksummed manifests, atomic finalization, redaction, resumable
collection. Import old replay/live/poll/proxy/criterion evidence and validate provenance.
Mock failure tests: child exits before result, timeout, invalid event, missing stats,
counter reset, crash during finalize, two concurrent scopes, wrong port, out-of-order events,
large result, parallel missing IDs, secret sentinel. No replay of mutation.

## M4 - conversational Rust driver

External Hermes executable + stream-json capability probe; no new Python glue.
Verify real plugin loaded, version/ABI and routing; native control absent plugin.
Implement multi-turn/resume, scoring, budget, cancellation, provider/model explicit
matrix, process cleanup. Compare same coding task against legacy live runner only on
equivalent observable metrics, not legacy first-record usage. Start mock/offline, then
explicitly approved small live run, followed by paired repetitions and complete tasks.
If historical host lacks a supported seam, mark unsupported; don't secretly retain a
Python benchmark bridge or reimplement Hermes and call it equivalent.

## M5 - matrix, reporting, version compatibility

Model/provider adapters, artifact version inventory, policy topologies, explicit capability
skip, sample scheduling, concurrency/cost limits. Rust-only charts/export/comparison.
Check deterministic report regeneration from collected evidence; comparison blocks
incompatible suite/model/metric versions. Include all planned and failed cells.
No default paid full matrix or implicit configured cheapest model.

## M6 - parity and cutover

Run new offline suites and approved live parity matrix. Verify native control, plugin
inline, actual supported proxy routes, exact model/served metadata and all task scorers.
Check no benchmark Python subprocess or import; external Hermes itself and Python
payload fixtures exempt. Update benchmark README, methodology, scripts/package/CI
references and relevant skills under ownership rules. Keep historical notes historical.
Add narrow offline correctness CI and optional explicit performance workflow if
approved; never run paid benchmark in ordinary CI. Product builds remain independent.
Validate both legacy imports and new reports. Before removal list every live consumer
with migration evidence. Release ceremony: Development-only benchmark assets do not
cross to Current unless explicitly authorized.

## M7 - delete only replaced harnesses

Remove after replacement and reference scan:

- bench/conversational/{harness,live,visualize,fixtures} Python packages and launcher
  shims harness.py, live_runner.py, visualize.py, conversations.py, __init__.py.
- bench/conversational/run_all.sh if no longer needed (or tiny Rust CLI forwarder).
- bench/proxy/bench_proxy.py, redundant shell launcher; preserve equivalent config data.
- bench/agents/mock_upstream.py and wire_compat.py after Rust protocol test coverage.
- bench/poll-worker.py after shared Rust live collector verified.
- bench/corpus/gen_corpus.py, verify_labels.py after Rust generator/tests and golden hashes.
- Maintain/scripts/bench/benchmark-eval.py and benchmark-report.py after Rust analysis/report.

Do NOT delete bench/corpus/code_python.py (payload), any Python plugin loader, generated
bindings/codegen, existing programmatic tests, user data or historical raw run artifacts.
Do not blindly remove pyproject/ruff configs needed by product. Scan tracked and local
references separately; don't delete gitignored data. Preserve old behavior evidence by
git history and schema importer. Remove unneeded benchmark dependencies only if no
remaining consumers.

## Acceptance

- Cargo workspace builds/lints/tests with pinned toolchain and no Python benchmark dependency.
- Fixture verification and wire/FFI correctness pass independently of timed measurements.
- Real Hermes calls are independently scored, actual requested/effective model and route
  known, unsupported cells explicit; no degraded-to-off treatment.
- Complete or explicitly incomplete usage/counter capture, final stats before teardown.
- No secrets in artifacts, no real worktree writes or unauthorized network, no orphan
  processes; cancellation does not replay effects.
- Historical run import preserves source provenance and missingness.
- Repeatable Rust reports with no synthetic claims, no mixed estimates/billing.
- Python benchmark deletion only after all replacement gates and consumer audit.
- Documentation/formatting checks and benchmark README commands verified.

No implementation, runtime tests, paid calls or deletions are authorized by this note
alone. User can activate each migration stage independently after the concurrent rename.
