---
name: rust-source-schema-audit
description:
    "Use when auditing atomic Rust source trees for semantic key duplication,
    kind-stutter, excess namespace facades, orphaned modules, incomplete
    migration ledgers or false condensation claims."
version: 1.1.0
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-source-schema-audit
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills:
            [
                rust-semantic-migration,
                rust-module-atomization,
                aphrodite-source-relations,
                aphrodite-testing-discipline,
            ]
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
        - Maintain/SourceSchema/Source/Main.rs
mutation_level: read-only
---

# Audit the Atomic Source Schema

This is a read-only review skill. Never rewrite a source tree merely because an
audit finds nonconforming legacy files. Separate a legacy inventory, a proposal,
an applied migration and a compiler-verified result.

## Inventory

Pin the exact branch/commit and both Source roots. Include tracked Rust source
files, module declarations and target roots; exclude vendor, target, scratch and
unrelated benchmark crates unless the task includes them. Inventory non-Rust
assets and generated bindings separately. Cargo build.rs, examples and tests
have separate conventions and must not disappear from the contract ledger. Git
tree enumeration is sufficient for counts and physical paths, not item-level
proof.

Read-only commands from the real repo root:

```sh
git rev-parse HEAD
git ls-files 'crates/aphrodite/Source/*.rs' 'crates/aphrodite-hermes/Source/*.rs'
find crates/aphrodite/Source crates/aphrodite-hermes/Source -name mod.rs
rg -n '(^|::)(Fn|Struct|Enum|Const)::(Fn|Struct|Enum|Const)' crates
cargo metadata --no-deps --format-version 1
```

The grep is a candidate finder only: aliases, macros, cfg, comments and
associated names require resolution. For the mechanical invariants run
`Maintain/SourceSchema` - a standalone `syn` parser that answers declarations,
collisions, imports, reachability, atomicity and ownership in one pass and exits
non-zero on a violation from any audit except the advisory `ownership`; see
[the auditor](references/source-schema-auditor.md) for its command, its tree
model and what it cannot see, and
[atomicity and ownership](references/atomicity-and-ownership.md) for the class
table behind `--audit atomicity`. Contract review stays manual. Cargo metadata
may need a valid workspace checkout. Record unavailable probes honestly.

**The four advisory Python checkers are retired.** `check-use-paths.py`,
`check-mod-declarations.py`, `check-orphan-modules.py` and
`line-multiset-diff.py` were deleted with the migration: they tested a declared
file's existence, guessed reachability from ancestor file names, inspected only
`use crate::` paths, and compared line multisets. Do not reintroduce them and do
not follow an older instruction that names one - run the auditor. The line
multiset has no auditor equivalent; substitute a `--format json` audit before
and after the move, or a `git diff` against the pinned commit.

## When to Use

- Auditing a `Source/` tree before or after a migration wave, or answering a
  card that asks whether a module graph, a condensation claim or a move ledger
  is sound.
- The compiler reports E0428 (a name declared twice), E0255 (a `use .. as X`
  rebinding a module) or E0432/E0433 (an unresolved path) and its own suggestion
  is the wrong repair.
- A `.rs` file may exist that no declaration reaches, or a declared child may
  have no file on disk.
- Any read-only review of atomicity, ownership or contracts in the ARRT tree.

## Map

- [The auditor](references/source-schema-auditor.md) - the `syn` tool that
  answers the structural invariants, the tree model it implements, its blind
  spots, and how to prove it still detects the failure it was written for.
- [Atomicity and ownership](references/atomicity-and-ownership.md) - how the
  audit decides a file's class (atomic, with-relationships, schema-index,
  documented-exception, facade, implementation, harness, generated, root), what
  is not a definition, which definition is canonical, why `ownership` is
  advisory, and how to add a gate without breaking mirror parity.

## Audit dimensions

1. Physical paths: count files, folders, facade candidates, kind-named files,
   unary kind directories, exact and case-folded collisions, and source-relative
   character lengths. Measure median and maximum depth. A small mod.rs is not
   necessarily empty, and a file with multiple declarations may be a valid
   structural index. Inspect before calling it removable.
2. Definition atomicity: count independent item definitions and indivisible
   trait impls, note local helpers, test harnesses and named external symbols.
   Distinguish item count from file count. Triage every multi-item file into
   exactly one class, decided by CONSUMERS, not by the `pub` keyword:
    - inseparable - leave whole: a type and its impls (trait impls whole;
      inherent impls only when the methods are one API), enum variants, struct
      fields, and several `#[cfg]` arms of one item (only one arm exists per
      target);
    - implementation detail - document: a const, static, type alias or private
      helper with no consumer outside its own file. It stays, and the file's
      leading inner-doc block gains one line beginning `Implementation detail:`
      that names the item and what uses it. An undocumented one is a violation,
      and so is a documented one that is referenced from another file - a shared
      item is not a detail;
    - genuine violation - extract: a named item with consumers in other files or
      in child modules, sitting beside a definition it does not belong to. It
      gets its own `<Parent>/<Name>.rs` holding the kind name (`Fn`, `Const`);
      the parent only declares `pub mod Name;`, and every call site is repointed
      at `Name::Fn` in the same pass. Never a `use self::Name::Fn as Name;`
      shim - a re-export is a second name for one thing, at any visibility. An
      unnamed `const _: () = assert!(..)` is an assertion on its entry, not a
      definition. A facade doc's "one file per family" is a grouping claim, not
      a definition boundary: a family of public helpers with separate consumers
      is still N definitions. The converse holds - when the family root's doc
      enumerates the methods as one API ("the rest are its terms"), keep them
      whole; that doc is the layout constraint.
3. Semantic address: resolve the context, operation/relation and subject. Look
   for repeated owner words, kind-stutter, transposed parallel families,
   ambiguous subjects and generic catch-alls. Evaluate whether the relation is
   actually meaningful. Detect two logical keys resolving to one path or two
   paths exposing the same definition via aliases.
4. Module graph: inventory inline and external module declarations with logical
   paths and cfg expressions. Check owners and child directories. Detect
   ambiguous Foo.rs + Foo/mod.rs, undeclared Rust files, duplicate modules in
   the same active configuration and stale physical-path includes. A
   cfg-disabled or include!d file needs separate classification. Never infer
   orphanhood solely from a missing mod.rs.
5. Contracts: inspect Rust visibility, public API, C ABI symbols, serde/wire
   names, schemas, tests, macros, build/package metadata and source references.
   Compare against the baseline. A public path change is not automatically safe
   just because the C ABI is unchanged.

## Reporting template

Report exact baseline and candidate commits; inventory scope; counts per crate;
verified facts versus structural candidates versus estimates; proposed map
samples; severity and evidence per finding; migration prerequisites; and unrun
verification. A useful table has Old path, Proposed path, Kind, Reason, Owner,
Collision/contract risk and Evidence. Distinguish structure-only reduction from
definition deduplication (a separate logic change). No hard file-count target
overrides atomicity, ownership, or compatibility.

If using a file count, calculate (baseline - candidate) / baseline from the same
inventory. The ideal lower bound obtained by subtracting facade count is not a
verified target: some facades contain logic or docs, namespace indexes may
remain, and additional atomic splits can increase file count. Do not state
percentages for a proposed move until counted.

## Review checklist

- A path can be read as a semantic query, not as Rust syntax.
- One independent item has one canonical fully qualified address.
- Every multi-item file sits in the triage table with one class, and every
  class-2 file carries its `Implementation detail:` doc line; the grep count
  equals the class-2 row count.
- An extracted file holds exactly one item under the kind name and every call
  site names the leaf path (`Name::Fn`) - no shim keeps the old spelling alive.
- File sits beside its subordinate directory; no duplicate namespace owner.
- Pure namespaces are inline where practical, with documented exceptions.
- No arbitrary abbreviations, needless aliases, generated facades or new
  path-resolution tricks. The full word and acronym conventions stand.
- Operation/relation-first is applied deliberately within a meaningful context,
  not by blind reversal.
- No lost contracts, feature gates, docs, tests, assets or consumer paths.
- Candidate metrics and risks are traceable to a move ledger.

## Local claim-to-test matrix

| Claim                            | Evidence source                | Test                                      | Pass condition                  | Failure response       |
| -------------------------------- | ------------------------------ | ----------------------------------------- | ------------------------------- | ---------------------- |
| Accurate inventory               | Pinned git tree                | Count per scope                           | Reproducible totals             | Re-scope and recount   |
| No unaccounted definition        | Move ledger and Rust inventory | Compare item keys                         | All items mapped                | Flag missing row       |
| Namespace materialization valid  | Logical module graph           | Inspect resolution and cfg                | One active owner                | Flag ambiguity/orphan  |
| No false green                   | Verification log               | Inspect exit statuses and feature targets | Claims match actually run tests | Downgrade confidence   |
| Condensation preserves atomicity | Before/after item counts       | Compare definitions and exceptions        | No unauthorized merges          | Reject reduction claim |
