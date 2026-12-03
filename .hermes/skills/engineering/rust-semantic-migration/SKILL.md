---
name: rust-semantic-migration
description: "Use when planning or executing a behavior-preserving transition from directory-first Rust modules to atomic reverse-relational source addresses. Requires a reviewed semantic move ledger and phase-gated verification."
version: 1.0.0
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-semantic-migration
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills: [rust-module-atomization, rust-source-schema-audit, parallel-delegation-execution, aphrodite-testing-discipline, aphrodite-source-relations]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
    branches:
        - Development
owns:
    - Migration ledger, semantic relocation phases and transactional waves
    - Baseline, rollback, dependency order and public path contract review
depends_on:
    - aphrodite-orientation
    - aphrodite-boundaries
    - rust-source-taxonomy
    - rust-module-resolution
supersedes: []
verification:
    source_of_truth:
        - .hermes/skills/engineering/rust-source-taxonomy/SKILL.md
        - crates/aphrodite/Source/Library.rs
        - crates/aphrodite-hermes/Source/Library.rs
mutation_level: mutate
---

# Semantic Source Migration

This skill turns a proposed source schema into a verified move. It is not
authority to change behavior, merge independent items, touch submodules,
alter release identity or push unasked. Orient first. The current Development
tree and its tests are the baseline; the target map is a hypothesis.

## Phase 0 - Baseline

Capture repository root, branch, exact HEAD and remote tip, dirty state and
submodule status. In a GitHub/API-only workflow capture the actual branch
head and tree, and use an expected-head lease; report that local build gates
are unavailable rather than calling a remote edit a tested migration.
Record target roots, Cargo metadata, supported features, public Rust paths,
C ABI exports, serialized fixtures, generated bindings, test names/counts,
fixture/asset inclusion paths, and line/file/directory/path-length metrics.
Use .hermes/tmp for scratch. Never restore an unrelated dirty workspace or
rewind Development to undo a partial migration.

## Phase 1 - Classify before moving

Inventory definitions rather than counting files. Identify free functions,
types, constants, statics, trait impls, inherent methods, tests, module-only
files, inline modules, generated code, non-Rust assets and multiple crate
roots. Read bodies, caller paths and feature gates. Create one ledger row per
independent item (including a private item); a module-only index has its own
structural row and no item key. Keep a permanent mapping from baseline
definition identity to proposed address through every intermediate phase.

Use references/move-ledger.md. No two unrelated definitions may target the
same case-folded path. A file with multiple independent definitions expands
to multiple rows; do not conceal that in a net count. Repeated names are not
duplicates. Deduplication of behavior, if requested, belongs in a separate
logic refactor with its own tests.

Reject a proposed move if it changes external wire/ABI identity, crosses a
feature boundary, expands public visibility, loses a private field, breaks
the test contract, or changes the public Rust API without an explicit decision.
Classify each as unchanged, migrated, blocked or documented exception. The
reviewed mapping must be injective for item keys.

## Phase 2 - Collapse structural duplication

First remove unary kind directories with their canonical atomic file, e.g.
Path/Classify/Fn.rs -> Path/Classify.rs. Preserve body, docs, cfg, visibility
and external identifiers; rewrite references, child declarations and file
includes. Do not split one trait impl. Move named module files beside their
child folders where needed. For a namespace-only facade, move its declarations
and attributes into an inline module in the nearest logical owner when
practical; preserve documentation. Delete the old file only when every
declaration is represented exactly once. Verify the structural delta and
build the affected target plus consumers before the next wave.

## Phase 3 - Transpose semantic families

Operation/relation first, subject last, inside the smallest meaningful
context. Start with one bounded family (Git status or tool schema/registration
are good candidates); never rewrite the whole tree by reversing strings.
Where a collision occurs, distinguish actual concepts (record versus parse,
class versus classify). Move the complete dependency closure, including
associated impls, tests, consumers and module declarations. Cross-crate
consumers must be part of the same transactional wave. Maintain no new
permanent pub use aliases. Preserve existing published compatibility until
the migration's API policy explicitly permits removal.

## Phase 4 - Validate and publish only when authorized

Structural checks: one owner per namespace, no unresolved declarations,
one canonical target per independent item, no stale references in live docs,
scripts or tests, same assets and target roots, no new kind-only directories
or synthetic facades. Review the resolved Rust graph, not a filename regex.
Report actual deltas including added files when strict atomization splits
multi-item files. See rust-source-schema-audit.

Compile and test separately (root of the actual checkout; record command,
cwd, commit/tree, feature set, exit status, test count and blocked dependencies):

```sh
cargo check --workspace --all-targets
cargo check --workspace --all-targets --all-features
cargo check -p aphrodite --no-default-features --lib
cargo check -p aphrodite-hermes --all-targets
cargo test -p aphrodite --no-default-features --lib
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
python3 Maintain/check_ffi_contract.py
```

Run the repo's real packaging tests, bindings regeneration/drift checks,
plugin tests and live round-trip through the actual loader per
aphrodite-testing-discipline. Inspect script arguments and current CI before
invoking. Compare discovered test names (normalized through ledger when
module paths change), counts, fixture bytes, symbol list, API/wire output,
and package contents. Do not conflate an unrun command with a failed command.
A remote docs-only commit needs docs/manifest verification, not a claim that
this source migration has passed.

## Delegation and failure recovery

Assign disjoint semantic families plus explicit ownership of shared module
indexes and call sites. The parent owns shared roots and final integration.
Give each worker baseline, complete map for its slice, external callers,
allowed files, gates, and expected output. Do not let two agents concurrently
rewrite the same facade or cross-crate path. Gate by actual dependencies,
not scheduling convenience. Verify the worker's actual tree, not its report.
Capture the last green checkpoint; if a wave fails, repair it or reverse only
its recorded changes. Never hard reset a moving branch or overwrite other
workers. Do not delete user work. Keep one reviewable, behavior-preserving
change per wave and follow the repo's publication boundaries.

## Local claim-to-test matrix

| Claim | Evidence source | Test | Pass condition | Failure response |
| ----- | --------------- | ---- | -------------- | ---------------- |
| Lossless relocation | Item move ledger | Baseline/candidate identity comparison | Every item accounted for | Restore missing item |
| No hidden target collision | Destination plan | Exact and case-folded path scan | Unique paths per item | Reclassify |
| No test silently lost | Test discovery baseline | Compare normalized names and counts | Equal set or approved delta | Restore declarations |
| Consumer contracts intact | Cargo/ABI/wire baseline | Full target matrix and real plugin tests | Same contracts and passing gates | Repair or block |
| No uncontrolled mutation | Git baseline | Compare changed paths | Only approved scope | Stop and reconcile |
