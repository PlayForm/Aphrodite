# Rust orientation examples (not implemented)

All code is illustrative, not compiled. Names and placement subject to post-ARRT
taxonomy and dependency review. This is a separate harness development line.

## 1. Typed plan and topology

```rust
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Suite {
    Micro, Service, Replay, Conversation, Longitudinal,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Topology {
    HermesNative, PluginInline, ProxyCache, ProxyToken,
    PluginCache, PluginToken, PluginDual, ProxyPass,
}

struct Artifact {
    version: String,
    commit: Option<String>,
    sha256: String,
    platform: String,
}

struct Cell {
    id: String,
    suite: Suite,
    topology: Topology,
    task_digest: String,
    hermes: Artifact,
    binary: Option<Artifact>,
    loader: Option<Artifact>,
    dylib: Option<Artifact>,
    provider: String,
    requested_model: String,
    policy_digest: String,
    replicate: u32,
}
```

Identity fields deliberately explicit. Artifact digest mandatory for local binary,
unsupported/unknown provenance represented rather than guessed. Plan selects cells
without executing paid model calls. See matrix.example.toml for candidate manifest.

## 2. External Hermes driver

```rust
use std::process::Stdio;
use tokio::process::Command;

fn command(spec: &ValidatedSpec) -> Command {
    let mut child = Command::new(&spec.hermes_executable);
    child
        .env_clear()
        .envs(spec.allowlisted_environment())
        .env("HERMES_HOME", &spec.isolated_home)
        .current_dir(&spec.workbench)
        .args(["chat", "-q"])
        .arg(&spec.synthetic_prompt)
        .args(["--format", "stream-json"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null())
        .kill_on_drop(true);
    // Append only flags verified for this executable version.
    child.args(spec.validated_model_route_flags());
    child
}
```

ValidatedSpec is proposed. Use query file if supported to avoid argv prompt exposure.
kill_on_drop only handles child, not whole process tree; implement OS supervisor.
Real sandbox wraps spawn; cwd/env alone are not confinement. No secrets in args.
Drain both pipes concurrently, cap event line length, parse incremental UTF-8 and
preserve truncation/invalid line evidence. Use bounded channels/backpressure.

## 3. Stream normalization

```rust
#[derive(serde::Deserialize)]
#[serde(tag = "type")]
enum HermesEvent {
    #[serde(rename = "system")]
    System { subtype: String, session_id: Option<String>, model: Option<String> },
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "tool_use")]
    ToolUse { name: String, tool_call_id: Option<String>, input: Option<serde_json::Value> },
    #[serde(rename = "tool_result")]
    ToolResult {
        name: String, tool_call_id: Option<String>,
        output: String, duration_ms: Option<u64>, is_error: Option<bool>,
    },
    #[serde(rename = "result")]
    Result {
        session_id: Option<String>, exit_code: i32,
        text: String, tokens: Option<serde_json::Value>,
        duration_ms: Option<u64>, error: Option<String>,
    },
}
```

Inspect raw JSON type before deserializing and preserve unknown event separately.
The observed stream output is capped; label display-only. Missing tool_call_id
means correlation uncertain, not match by name. A terminal result's token object
is not automatically complete usage. Validate version and fields. Real adapter
handles unknown/malformed events and session rotation. Do not log full unsanitized JSON.

## 4. Metric missingness

```rust
enum Evidence<T> {
    Observed { value: T, source: Source, coverage: Coverage },
    Estimated { value: T, method: String },
    Unavailable { reason: String },
}
struct Usage {
    input_uncached: Evidence<u64>,
    cache_read: Evidence<u64>,
    cache_write: Evidence<u64>,
    output: Evidence<u64>,
    reasoning: Evidence<u64>,
}
```

Provider adapter documents overlapping counters; separate normalized buckets only
if derivable. Don't sum Estimated with Observed for billed-cost claims. Final result
stores outcome separately from evidence completeness.

## 5. Lifecycle sketch

```rust
async fn run_cell(cell: &Cell, collector: &mut Collector) -> Result<Outcome, Error> {
    let sandbox = stage_and_verify(cell).await?;
    let mut proxy = start_verified_proxy_if_needed(cell, &sandbox).await?;
    collector.initial_proxy_snapshot(&mut proxy).await?;
    let mut agent = start_verified_hermes(cell, &sandbox).await?;
    let execution = drain_and_supervise(&mut agent, collector).await;
    // Collect before stopping owned proxy processes, even on failure.
    let final_metrics = collector.final_proxy_snapshot(&mut proxy).await;
    let cleanup = stop_owned_processes(agent, proxy).await;
    collector.record_cleanup_and_gaps(final_metrics, cleanup)?;
    let score = independent_score(&sandbox, cell, &execution).await?;
    collector.finalize(execution, score).await
}
```

Pseudo-code omits guards for early error/cancel; implementation MUST use RAII/supervisor
and finalize failures even if start/snapshot/scorer fails. Snapshot errors are gaps,
not zeros. Do not rerun effects to recover evidence.

## 6. Event and result sample

```json
{"schema_version":1,"run_id":"example","cell_id":"cell-01","attempt_id":"a1","seq":4,"source":"hermes-stream","kind":"tool_result","elapsed_ns":90000000,"payload":{"name":"terminal","tool_call_id":"call-1","coverage":"display_only","is_error":false}}
```

```json
{"schema_version":1,"cell_id":"cell-01","attempt_id":"a1","outcome":"evidence_incomplete","agent_exit":0,"task_score":{"passed":true,"rubric":"coding-v1"},"usage":{"status":"unavailable","reason":"native usage export missing"},"proxy":{"status":"unavailable","reason":"final scrape failed"}}
```

Task Passed may be scored independently while economic evidence incomplete. Separate
task score from attempt disposition and predeclared analysis eligibility. Zero
missing metrics must not imply zero cost.

## 7. Offline test examples (pseudocode)

- parse split UTF-8 JSONL and missing final result: preserve partial, no fake success.
- two parallel same-name calls without IDs: mark ambiguous correlation.
- wrong binary/port or plugin unavailable: invalid setup before paid model call.
- same model alias served different model: split stratum or mark unknown.
- collector restarts: exactly-once source event normalization, no agent re-execution.
- proxy stats final after agent exit but before proxy stop: correct delta.
- legacy baseline replay vs live: different topology semantics.
- failed scorer with exit zero: task not passed.
- zero successful tasks: cost/success undefined.
- untrusted SVG text and CSV formula prefixes: safely escaped.

See MIGRATION for staged gates. Do not run these as benchmark samples.
