# Run collection - versioned Rust event ledger

## 1. Artifact layout

```text
results/<run_id>/
  manifest.json                 immutable resolved plan, versioned schema
  plan.json                     expanded cells and skip reasons
  run-events.jsonl              state transitions, checkpoints
  cells/<cell_id>/<attempt_id>/
    identity.json
    effective-config.redacted.json
    events.jsonl                normalized append-only ledger
    evidence/                   redacted source captures, digests and coverage
    samples.jsonl               time-series proxy/process samples
    score.json                  independent evaluation
    result.json                 atomic finalized disposition
  report/                       derived CSV, JSON, Markdown, SVG
```

Workspaces/home/credentials are private ephemeral directories, not exportable result
artifacts by default. Keep artifact path relative; no absolute local usernames, credentials,
machine-specific paths or production transcripts in committed fixtures. Default run output
gitignored. Manifest records dataset/artifact digests, requested/effective route, versions,
run budget, environment, seed, schema and scoring policy. Atomic create/write/rename with
flush policy, exclusive IDs, no overwrite previous attempt.

## 2. Event envelope (proposed)

Each event includes schema_version, run_id, cell_id, attempt_id, monotonically increasing
sequence, received UTC, monotonic elapsed_ns, source, kind, optional session/turn/request/
call/parent IDs, correlation quality and payload. Preserve unknown fields when safely
redacted, reject unsupported major schema. Sources: Hermes stream, native usage,
session export/DB, proxy stats/metrics, tool evidence, process monitor, scorer,
or imported legacy. Do not imply tool progress event = model-visible payload.

Kinds: lifecycle, tool_started, tool_completed, model_request, model_response,
usage, ccr_create/retrieve/miss/evict, metric_sample, text_delta, artifact,
session_rotation, score, gap, error, terminal. Only emit kinds supported by actual source;
missing native hook events are explicitly gaps, not synthesized facts.
Use scoped source identity and native IDs for deduplication, not tool name.
Tool IDs may be absent, parallel same-name calls ambiguous; record unmatched and
correlation quality. Never invent causal link. Store raw/effective args only as permitted
and redacted. Record original/model-delivered/retrieved bytes separately where observed.

## 3. Collectors

- Stream JSONL: bounded parser, preserve line offsets, unknown event handling, final
  result and child exit reconciliation; separate stderr; no blind parse retry.
- Session: native export preferred, versioned read-only SQLite adapter only if documented/
  probed schema. Use consistent snapshot after flush, do not modify session DB.
  Follow actual session rotation/child IDs, avoid unrelated sessions. Schema/version evidence.
- Usage: per-request provider usage when observable, reconcile session totals; avoid
  double counting terminal aggregate and individual records. Capture auxiliary/subagent/
  retry/cache keepalive where available; separate unknown and estimates.
- Proxy: initial + sampled + final stats/metrics while own process alive, scrape status,
  actual port/mode/process identity. Counter delta per process instance; restart/reset
  -> new interval or gap. Don't sum duplicate exporter surfaces or assume fields across releases.
- CCR: marker/preview bytes, exact payload if consented and retained, retrieve attempts,
  hit/miss, scope/retention. Don't treat marker count as unique created entries.
- Process: wall time, CPU, RSS, I/O, exit status, startup/shutdown separately; platform
  limits and sampling interval recorded.
- Artifact/scorer: snapshot final workspace and declared checks, content hash, rubric.

Collector may operate during live run or import completed evidence offline. It never
starts a new model call. Resume collection from checkpoints idempotently; partial last
JSONL line quarantined, no repeated events. Preserve raw source position/hash for
reanalysis; atomic final summary and checksums; if state incomplete mark it.
Crash after a mutation is never grounds to replay execution automatically.

## 4. Privacy and storage

Secrets never passed argv, printed or stored in manifests. Redact before durable write
using trusted boundary; include synthetic canary tests, no real secrets. Default minimal
evidence: structured counters, redacted excerpts, content digests; opt-in full redacted
trajectory with retention/deletion. Raw network data may contain sensitive system prompts
and credentials; don't indiscriminately log. Record coverage and redaction, never promise
exactness of redacted/truncated bytes. Permissions owner-only, symlink/path traversal
defenses, bounded decompression and file sizes. Scope per run/cell; external upload opt-in.
Reports reference redacted artifacts and relative paths.

## 5. Legacy import

Import existing manifest+scenario/summary/turns (replay), variant/task/result+trajectory+
stream (live), poll-worker evidence, proxy JSON and Criterion outputs with explicit
adapter IDs. Preserve original schema, raw historical evidence when safe, version and
source digest. Map legacy baseline only with suite kind; unknown route remains unknown.
Treat first usage record/estimates/zero-after-stop metrics as incomplete provenance,
do not retroactively label measured. No forced conversion of historical byte ratios to tokens.
Unknown fields remain unknown. Export normalized JSON and explicit quality annotations.
Legacy artifact availability is a local audit task; don't assume gitignored run files
exist in remote tree.
