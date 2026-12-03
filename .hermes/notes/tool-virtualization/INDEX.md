# Tool virtualization - research dossier

Date: 2026-12-03. Status: **proposed; not authorized for implementation until
the active ARRT renaming/atomization pass completes**. These are development
notes, not active skills, release claims, or a request to modify the runtime. No
source relocation is prescribed here. Resolve semantic owners against the
post-migration tree.

## Objective

Minimize total inference cost and latency per verified successful task, not the
percentage of characters replaced by markers. Preserve Hermes as the execution,
authorization, scheduling, and provider-protocol owner. Extend Aphrodite as the
typed observation, reference, dataflow, and request-context layer. Keep the
existing CCR protocol readable during migration.

## Reading order

1. [EVIDENCE.md](EVIDENCE.md) - pinned source evidence, risks, and upstream
   contracts.
2. [CONTRACT.md](CONTRACT.md) - proposed audience, scope, storage, projection,
   and receipt contracts.
3. [TOOL-SUITE.md](TOOL-SUITE.md) - default tool modifications, dataflow, and
   schema strategy.
4. [CONTEXT.md](CONTEXT.md) - request-local selection, cache economics, and
   source relations.
5. [VALIDATION.md](VALIDATION.md) - phased work, test matrix, measurements, and
   stop conditions.

## Baselines

- Aphrodite:
  [Development ab0d45a](https://github.com/PlayForm/Aphrodite/tree/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23).
- Aphrodite-Hermes:
  [Development bfa900f](https://github.com/PlayForm/Aphrodite-Hermes/tree/bfa900f4792b0be4f18519d3c01319e4fd6073b2),
  the pinned plugin gitlink in the parent.
- Hermes Agent:
  [main 8c2837e](https://github.com/NousResearch/hermes-agent/tree/8c2837ef0957ebf99f6b60aca50619121e3384ee).
- See [per-session store isolation](../issue-53-per-session-store-plan.md) and
  [benchmark methodology](../../../bench/conversational/BENCHMARK-METHODOLOGY.md).

## Decision summary

- P0: secure audience discrimination, correct scope, pre-redaction terminal
  interception, and guaranteed recovery before enabling any stronger elision.
- P1: first-delivery verified receipts and typed projections; use native Hermes
  dispatch and programmatic execution rather than a replacement sandbox.
- P1: introduce non-destructive selection with stable cache prefixes and native
  fallback compaction.
- P2: optional relational and Code Mode profiles, bounded reference dataflow,
  revision-aware reuse, source relation index, and empirically tuned policies.

Evidence labels: **observed** = inspected committed code; **risk** = plausible
failure path, not reproduced; **proposal** = design to test; **gate** = required
before promotion. No live benchmark or security exploit was executed. External
results are comparative research only.

## Code and schema orientation

See [examples/INDEX.md](examples/INDEX.md) for before/after tool schemas,
synthetic transcripts, Python and Rust integration sketches, reference dataflow,
machine-readable fixtures, and offline validation examples. These remain
proposals, not live captures or active implementation instructions.
