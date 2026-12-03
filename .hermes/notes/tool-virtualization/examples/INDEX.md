# Tool virtualization - code and schema orientation

Status: **illustrative, not implemented, not a live capture**. This library
belongs to [the proposed research dossier](../INDEX.md). It is not the
authoritative historical capture catalog in .hermes/examples and is not an
active skill. No production files or runtime settings are changed. Wait for ARRT
renaming/atomization to finish before porting.

## Start here

1. [SCHEMA-BEFORE-AFTER.md](SCHEMA-BEFORE-AFTER.md): concrete API schema
   comparisons and conditional validation, provider portability, four-tool CCR
   consolidation.
2. [TRANSCRIPTS.md](TRANSCRIPTS.md): complete synthetic inference traces for
   success, failure, retrieval, process, file, and composed execution.
3. [HERMES-ADAPTER.md](HERMES-ADAPTER.md): Python adapter boundaries, native
   hooks, middleware, programmatic context, and optional engine integration.
4. [RUST-POLICY.md](RUST-POLICY.md): typed Rust semantic-policy sketch, storage
   receipt, normalization, and scope. No physical source layout prescription.
5. [DATAFLOW.md](DATAFLOW.md): native execute_code examples and proposed bounded
   relational graph, source index, and reference use.
6. [CONTEXT-SELECTION.md](CONTEXT-SELECTION.md): message-pair preserving
   selection, residency and cache examples.
7. [RETRIEVAL.md](RETRIEVAL.md): scoped exact retrieval, projection, pagination,
   expiry, and denial.
8. [TESTING.md](TESTING.md): fixture interpretation, synthetic test harness and
   integration verification requirements.
9. [RESEARCH-CONTINUATION.md](RESEARCH-CONTINUATION.md): preserved earlier
   proposals, deferred skills and unanswered questions.

## Machine-readable examples

- [schemas.json](schemas.json): 4 profiles: normalized native parameter shapes,
  Native+ additions, relational, and Code Mode. Descriptions shortened
  intentionally; these are not exact provider-rendered schemas.
- [calls.json](calls.json): 16 positive call examples and 8 negative cases.
- [observations.json](observations.json): 39 synthetic before/after result
  cases.
- [reference_model.py](reference_model.py): standard-library-only offline toy
  policy and scoped reference store; never runs commands, contacts network,
  imports Hermes, or touches repository source files.
- [test_reference_model.py](test_reference_model.py): tests for the toy model.
- [validate_examples.py](validate_examples.py): offline example schema and call
  validation (subset of JSON Schema plus cross-field rules, not a full provider
  validator).

All digests/aliases, paths, output, process IDs and counts are fictional
fixtures unless explicitly identified as inspected source. Coverage, result
shape, and storage semantics must be tested against the actual host. Proposed
delivery text is not a promised wire format. Prefer the existing CCR grammar
during migration.

## Source revisions

Hermes Agent
[30d0082](https://github.com/NousResearch/hermes-agent/tree/30d00825fb4253b34fb568e036f3a33988a9bc9e);
Aphrodite
[ffc4916](https://github.com/PlayForm/Aphrodite/tree/ffc4916fa50f8f6ae681af5ce846765622ce5aa5);
loader
[bfa900f](https://github.com/PlayForm/Aphrodite-Hermes/tree/bfa900f4792b0be4f18519d3c01319e4fd6073b2).
See pinned implementation evidence in [EVIDENCE.md](../EVIDENCE.md). The host
revision advanced since the dossier; schema fragments were re-inspected for this
example library.
