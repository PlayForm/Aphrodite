# Measurements - independent evidence and statistically valid claims

## 1. Metric taxonomy

| Suite | Primary | Secondary |
| --- | --- | --- |
| Micro | distribution of stage latency | throughput, allocations, input size |
| Service | end-to-end operation latency/throughput | p50/p95/p99, error rate, RSS, CPU, queue time |
| Replay | exact rendered bytes and observed transformation | estimated token count, preserved groups, marker coverage |
| Live | net cost per verified successful task + success rate | actual usage, elapsed, tool/inference counts, recall, quality |
| Longitudinal | success and cost across turns | stale/wrong retrieval, recovery, continuity, growth |
| Tests | invariant pass/fail | failures with reproducer; never benchmark ranking |

Micro uses Criterion with warmup, sample size, release build, black_box, stable fixture
and setup outside timed section when appropriate. Separate cold initialization, warm
steady state, store hit/miss, size distributions and pathological cases. Do not benchmark
test assertions or fixture generation as engine operation unless explicitly named.
Service uses real binary, mock upstream with known latency, isolates client/transport
overhead and startup; measure actual HTTP wire bytes, not /ccr/create heuristic estimate.
Compression ratio = original eligible bytes / delivered bytes (marker + preview + envelope
where defined). Store-side bytes are another metric; byte ratio != token savings.
Record sample count and percentile algorithm, not just averages.

## 2. Usage accounting

Normalize provider counters according to adapter semantics; input may include cache-read,
cache-write may be subset or separate, reasoning may be included in output. Store raw
source with meaning and normalized non-overlapping buckets only when derivable.
Never double count aggregate session totals + per-call records. Use integer token
counts and decimal/fixed-point money; no float currency accumulation.
Observe prompt+schema+directives+retrieval+retry+auxiliary calls, output/reasoning, cached
read/write; include cache warmup where part of treatment. Model served route and dated price.
Unknown is nullable with reason/source/coverage, not 0. Estimated char/token metrics in
separate fields and chart series. Provider final usage, session delta and proxy estimates
may disagree; show reconciliation gap, exclude from billed-cost claim if unresolved.

Cost for complete usage and known rates:
uncached_input * rate_input + cached_read * rate_read + cached_write * rate_write
+ output * rate_output + separate reasoning/other charges if not included.
Include paid auxiliary/failed calls, tool API charges and applicable fees.
Report per-run sum and cost per successful task = total attributed spend / number Passed;
if zero successful tasks, undefined, not 0. Separate infrastructure/invalid costs and
report inclusive spend; predeclare primary analysis and exclusions. Estimate cost
for unknown prices separately, never invent price.

## 3. Behavioral measurements

Task score independent from agent completion. Paired task/model/version trials; same
fixture, tool grant, resource limit, provider, effort, context and pricing window where
feasible. Randomized interleaved order; repeat with preregistered sample size/power or
explicit exploratory designation. Do not report single-run superiority as conclusive.
Use paired differences or blocked bootstrap confidence intervals, task-level resampling
rather than treating tool calls as independent trials. Success non-inferiority margin
predeclared; report absolute rates and intervals. Show failure categories and denominator.
Latency per successful task and all attempts separately; timeouts/censoring reported.
Do not aggregate incompatible hardware/model/provider/versions without stratification.
Correctness/security failures are hard gates not averaged into performance.

Recall precision/recall needs labeled evidence opportunities and independent scorer;
marker count and retrieval count are descriptive only. Track necessary/unnecessary recall,
misses, duplicate retrieves, stale use, verification errors, lost constraints, number of
actual tool executions, inference requests and retries. Task cost includes added tool schemas,
prompt injections, retrieval and extra model turns. Compare cache cold and warm separately.
Future virtualization policy experiments are separate from current functionality.

## 4. Reports entirely in Rust

Generate machine JSON with schema/version and uncertainty, CSV (escape spreadsheet formula
prefixes for untrusted values), Markdown summary and standalone SVG using escaped text.
Separate dashboards per suite, model/version/policy/topology, success parity vs cost,
latency distributions, context timeline from measured/estimated source, CCR creates/
retrievals, coverage gaps, provenance links. No charts implying unknown is zero.
Avoid radar charts with arbitrary normalized axes unless explicitly defined.
Report table lists planned, eligible, executed, valid, failed, incomplete, excluded and
unsupported cells. Display actual sample counts and task outcomes next to savings.
Historical reports are not rewritten; import outputs link original revision.
No fabricated benchmark number in README; publish only verified run IDs with reproducible
manifest and evidence summary.
