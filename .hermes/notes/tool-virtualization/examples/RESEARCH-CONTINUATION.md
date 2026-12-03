# Supplement - preserve earlier research propositions

This is orientation, not a change to the prior dossier's priorities.

## Earlier concepts retained

- Five delivery modes: Full, Project, Compress, Reference, Ack; Reuse is
  separate execution optimization and must validate version, environment,
  dependencies and authorization.
- Four CCR families (retrieve/search/inspect/manage) are documented in
  [SCHEMA-BEFORE-AFTER.md](SCHEMA-BEFORE-AFTER.md).
- Ledger relations and typed Rust sketches: [RUST-POLICY.md](RUST-POLICY.md).
- Keep/Hide/Recall/Narrow/Pin/Release:
  [CONTEXT-SELECTION.md](CONTEXT-SELECTION.md).
- Command-specific cargo/git, search, patch and process receipts:
  [TRANSCRIPTS.md](TRANSCRIPTS.md) and observations.json. Git status/diff is
  requested data; preserve path/branch/hunk context. Git fetch/push is an
  external mutation: retain destination, result and consent. Git check/diff exit
  meanings differ by flags; don't classify by command substring.
- Future durable dataflow, typed selection/joins and source relations:
  [DATAFLOW.md](DATAFLOW.md).

## Proposed skill backlog (not active skills)

After implementation, evidence and governance review, consider whether to extend
current owner skills rather than create overlapping rules. Candidate topics:
tool-virtualization, tool-elision, tool-projection, tool-override, middleware,
result-audience, execution-fusion, schema-compression, result-ledger,
reference-lifecycle, semantic-cache, context-economics, source-relations. Do not
create or activate these skills now. Check canonical manifest and ownership.

## External research leads

Existing dossier references Anthropic programmatic tool calling, Cloudflare Code
Mode, observation masking and MCP structured content. Earlier research also
identified DTOC (https://arxiv.org/abs/2609.26121) and VISTA
(https://arxiv.org/abs/2606.30005) as leads for reversible agent-directed output
compression and typed working memory. These two citations and any numerical
claims from earlier conversation should be re-verified against original papers
before inclusion in benchmark or release material. No numerical comparisons are
treated as reproduced results.

## Unresolved design decisions

- Public upstream audience metadata versus private ContextVar compatibility
  adapter.
- Post-redaction capture seam versus post-finalization transform only.
- Durable shared storage, native archive-backed retrieval, or a scoped store
  adapter.
- Native context engine with composable selector versus Aphrodite delegating
  engine.
- Delivery-only view metadata transport through full approval/dispatch path.
- Whether minimal tool profiles outperform familiar native schemas in task
  success.
- Whether explicit context lifecycle tools improve behavior over deterministic
  policy.
- Whether atomic relation indexing beats ordinary native search and source read.
- How to calibrate recall probability, cache break-even and per-model policies.

Each decision needs a concrete probe; no implementation during the current ARRT
pass.
