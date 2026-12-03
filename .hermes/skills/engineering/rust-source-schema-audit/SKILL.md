---
name: rust-source-schema-audit
description: "Use when auditing atomic Rust source trees for semantic key duplication, kind-stutter, excess namespace facades, orphaned modules, incomplete migration ledgers or false condensation claims."
version: 1.0.0
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-source-schema-audit
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills: [rust-semantic-migration, rust-module-atomization, aphrodite-source-relations, aphrodite-testing-discipline]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
    branches:
        - Development
owns:
    - Read-only structural inventory and architectural review
    - Metrics, migration completeness and confidence labels
depends_on:
    - aphrodite-orientation
    - rust-source-taxonomy
    - rust-module-resolution
supersedes: []
verification:
    source_of_truth:
        - .hermes/skills/engineering/rust-source-taxonomy/SKILL.md
        - crates/aphrodite/Source/Library.rs
        - crates/aphrodite-hermes/Source/Library.rs
mutation_level: read-only
---

# Audit the Atomic Source Schema

This is a read-only review skill. Never rewrite a source tree merely because
an audit finds nonconforming legacy files. Separate a legacy inventory,
a proposal, an applied migration and a compiler-verified result.

## Inventory

Pin the exact branch/commit and both Source roots. Include tracked Rust source
files, module declarations and target roots; exclude vendor, target, scratch
and unrelated benchmark crates unless the task includes them. Inventory
non-Rust assets and generated bindings separately. Cargo build.rs, examples
and tests have separate conventions and must not disappear from the contract
ledger. Git tree enumeration is sufficient for counts and physical paths, not
item-level proof.

Read-only commands from the real repo root:

```sh
git rev-parse HEAD
git ls-files 'crates/aphrodite/Source/*.rs' 'crates/aphrodite-hermes/Source/*.rs'
find crates/aphrodite/Source crates/aphrodite-hermes/Source -name mod.rs
rg -n '(^|::)(Fn|Struct|Enum|Const)::(Fn|Struct|Enum|Const)' crates
cargo metadata --no-deps --format-version 1
```

The grep is a candidate finder only: aliases, macros, cfg, comments and
associated names require resolution. Use a Rust parser or manual item
inspection plus the compiler for semantic results. Cargo metadata may need a
valid workspace checkout. Record unavailable probes honestly.

## Audit dimensions

1. Physical paths: count files, folders, facade candidates, kind-named files,
   unary kind directories, exact and case-folded collisions, and source-relative
   character lengths. Measure median and maximum depth. A small mod.rs is not
   necessarily empty, and a file with multiple declarations may be a valid
   structural index. Inspect before calling it removable.
2. Definition atomicity: count independent item definitions and indivisible
   trait impls, note local helpers, test harnesses and named external symbols.
   Distinguish item count from file count. Flag multi-independent-item files
   with a reasoned split recommendation; do not flag enum variants or fields.
3. Semantic address: resolve the context, operation/relation and subject.
   Look for repeated owner words, kind-stutter, transposed parallel families,
   ambiguous subjects and generic catch-alls. Evaluate whether the relation
   is actually meaningful. Detect two logical keys resolving to one path or
   two paths exposing the same definition via aliases.
4. Module graph: inventory inline and external module declarations with
   logical paths and cfg expressions. Check owners and child directories.
   Detect ambiguous Foo.rs + Foo/mod.rs, undeclared Rust files, duplicate
   modules in the same active configuration and stale physical-path includes.
   A cfg-disabled or include!d file needs separate classification. Never infer
   orphanhood solely from a missing mod.rs.
5. Contracts: inspect Rust visibility, public API, C ABI symbols, serde/wire
   names, schemas, tests, macros, build/package metadata and source references.
   Compare against the baseline. A public path change is not automatically
   safe just because the C ABI is unchanged.

## Reporting template

Report exact baseline and candidate commits; inventory scope; counts per crate;
verified facts versus structural candidates versus estimates; proposed map
samples; severity and evidence per finding; migration prerequisites; and
unrun verification. A useful table has Old path, Proposed path, Kind,
Reason, Owner, Collision/contract risk and Evidence. Distinguish structure-only
reduction from definition deduplication (a separate logic change).
No hard file-count target overrides atomicity, ownership, or compatibility.

If using a file count, calculate (baseline - candidate) / baseline from the
same inventory. The ideal lower bound obtained by subtracting facade count
is not a verified target: some facades contain logic or docs, namespace
indexes may remain, and additional atomic splits can increase file count.
Do not state percentages for a proposed move until counted.

## Review checklist

- A path can be read as a semantic query, not as Rust syntax.
- One independent item has one canonical fully qualified address.
- File sits beside its subordinate directory; no duplicate namespace owner.
- Pure namespaces are inline where practical, with documented exceptions.
- No arbitrary abbreviations, needless aliases, generated facades or new
  path-resolution tricks. The full word and acronym conventions stand.
- Operation/relation-first is applied deliberately within a meaningful
  context, not by blind reversal.
- No lost contracts, feature gates, docs, tests, assets or consumer paths.
- Candidate metrics and risks are traceable to a move ledger.

## Local claim-to-test matrix

| Claim | Evidence source | Test | Pass condition | Failure response |
| ----- | --------------- | ---- | -------------- | ---------------- |
| Accurate inventory | Pinned git tree | Count per scope | Reproducible totals | Re-scope and recount |
| No unaccounted definition | Move ledger and Rust inventory | Compare item keys | All items mapped | Flag missing row |
| Namespace materialization valid | Logical module graph | Inspect resolution and cfg | One active owner | Flag ambiguity/orphan |
| No false green | Verification log | Inspect exit statuses and feature targets | Claims match actually run tests | Downgrade confidence |
| Condensation preserves atomicity | Before/after item counts | Compare definitions and exceptions | No unauthorized merges | Reject reduction claim |
