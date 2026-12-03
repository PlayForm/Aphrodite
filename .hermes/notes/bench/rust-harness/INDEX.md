# Rust-only benchmarking - independent development line

Date: 2026-12-03. Status: **proposed; first deliverable is this development dossier**.
This line is independent of ARRT source renaming and tool virtualization. Do not mix
production source moves, delivery-policy experiments or releases into benchmark migration.
No benchmark was executed, no current harness deleted, no Rust runtime code changed.

## Goal

Replace all Aphrodite-owned Python benchmark execution, generation, collection, analysis
and visualization with Rust. Preserve external Hermes Agent as the agent under test, not
rewrite Hermes itself. Its executable may use Python internally. No Aphrodite Python
benchmark wrapper, embedded interpreter, Python package dependency, matplotlib/tiktoken
runtime dependency, or Python subprocess glue in the replacement.

Treat tests, replay, microbenchmarks, service measurements and actual agent evaluations as
different kinds of evidence. A programmatic test exercises correctness, not product value.
A real conversation benchmark must run a real agent, execute actual tools, capture cost
and outcome, and independently score the task. Repeated trials and a durable run collection
must support all explicitly configured compatible models/providers, Aphrodite versions,
plugin revisions, Hermes versions and policies. No uncontrolled paid sweep of every model.

## Reading order

1. [AUDIT.md](AUDIT.md) - existing files, concrete measurement flaws, ownership.
2. [ARCHITECTURE.md](ARCHITECTURE.md) - independent suites, Rust workspace, commands.
3. [MATRIX.md](MATRIX.md) - version/model/policy routing and capability discovery.
4. [CONVERSATION.md](CONVERSATION.md) - actual Hermes subprocess driver and task scoring.
5. [COLLECTION.md](COLLECTION.md) - event ledger, run artifacts, legacy import, privacy.
6. [MEASUREMENT.md](MEASUREMENT.md) - statistical methods, metrics and reports.
7. [MIGRATION.md](MIGRATION.md) - gated implementation, Python deletion map and acceptance.
8. [EXAMPLES.md](EXAMPLES.md) - illustrative Rust contracts and run/config examples.
9. [matrix.example.toml](matrix.example.toml) - synthetic, non-executable orientation manifest.

Preserve the existing [formal methodology](../../../../bench/conversational/BENCHMARK-METHODOLOGY.md)
and [September live-run record](../BENCH-SESSION-2026-09-23.md) as historical evidence,
not as current implementation claims. See also [virtualization research](../../tool-virtualization/INDEX.md)
for later policy ablations; this harness must work with existing releases before those proposals.

## Pinned source

- [Aphrodite Development 58f576e](https://github.com/PlayForm/Aphrodite/tree/58f576e90f1ce21c3f2a248a1db20a3b9fa5d2cb).
- [Hermes main 403e210](https://github.com/NousResearch/hermes-agent/tree/403e21026342e4fb5856fee10926213e10b9e678).
- Parent gitlinks: Aphrodite-Hermes bfa900f4792b0be4f18519d3c01319e4fd6073b2,
  headroom ca834f01e049e225a45efc21bb80492f3c4c1a5a, rtk
  1b2c07c7cea817541992995753acdab7ffd4a831.

Evidence is static inspection. Release inventory enumeration through the connected GitHub
tag endpoint failed; do not infer a complete version catalog from README or release notes.
Version discovery and capability probing are required implementation tasks.
