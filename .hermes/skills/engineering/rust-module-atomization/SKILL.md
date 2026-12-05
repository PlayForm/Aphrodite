---
name: rust-module-atomization
description:
    "Use when splitting Rust definitions into atomic semantic source files
    without behavior changes, preserving nameless exports and the
    reverse-relational taxonomy."
version: 2.0.0
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-module-atomization
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills:
            [
                rust-semantic-migration,
                rust-source-schema-audit,
                parallel-delegation-execution,
                test-driven-development,
            ]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
    branches:
        - Development
owns:
    - One-independent-definition extraction and safe splitting
    - Preservation of behavior, tests, docs and language-required indivisible
      items
depends_on:
    - rust-source-taxonomy
    - rust-module-resolution
    - rust-atomic-contracts
    - aphrodite-orientation
supersedes: []
verification:
    source_of_truth:
        - .hermes/skills/engineering/rust-source-taxonomy/SKILL.md
        - crates/aphrodite/Source/Library.rs
        - crates/aphrodite-hermes/Source/Library.rs
mutation_level: mutate
---

# Rust Module Atomization

## When to Use

Use when a Rust definition must reach its canonical ARRT address, or a
multi-item file must be split into one independent definition per file, without
changing behavior, visibility, wire contracts or test identity.

Atomize the independent definition, not its Rust declaration kind. The canonical
source layout is owned by rust-source-taxonomy. The current directory-first tree
is legacy input; do not create Foo/Fn.rs plus Foo/mod.rs, even as a baseline
step. Move a single-item file directly to its semantic address. Create a child
folder only when a relationship requires one; namespace-only declarations can be
inline. Preserve one definition per file and kind-named exports. For relocation
across families follow rust-semantic-migration and for compiler mechanics
rust-module-resolution.

## Atomic split procedure (phase-gated)

1. Orient and baseline the actual checkout, both crates, target/feature graphs,
   public Rust/ABI/wire contract and test name sets. Read the source and callers
   before planning any extraction. Distinguish independent definitions from
   fields, variants, trait methods, local bindings and structural module
   declarations. Record a move ledger.
2. Choose a semantic key for every item. Put operation and relation before
   subject within a meaningful context; keep words complete and acronyms
    **fully cased** - `NPM`, `CLI`, `JSON`, `URL`, `ID`, never `Npm` / `Cli` /
    `Json`. "Capitalized" is the wording this line used to carry, and it
    licensed title-case file names (`Build/CLI/Cli.rs`, `Build/JsonEdit.rs`)
    for years; a semantic key that is an acronym is cased in the file name, the
    `mod` line and every `use` path together. The full inventory, and the
    command-vs-identifier exception, live in `house-identifier-style`. A single function exports Fn, a type Struct or Enum, and so on.
   No duplicate kind component in the filename. A canonical file beside its
   child directory can own an item plus module declarations. Read the family
   root's own doc before choosing the name: a facade that states its split rule
   (`split by the leaf each test exercises`, `one file per route group`) decides
   the replacement name, and that sentence must be updated with it.
3. Pure extraction: move bodies, docs, attrs and cfg without logic edits. Keep
   the full trait impl indivisible; separate inherent methods where legal and
   preserve their names. Private independent helpers need their own semantic
   key. Review actual visibility, target roots and scope; do not
   indiscriminately widen. Rebuild resolved imports and references for all
   consumers, including tests and the sibling crate. No `pub use` of any
   visibility - `pub(crate) use` and `pub(super) use` included - so each
   consumer is repointed at the leaf path in the same wave. Preserve pinned
   external names.
4. Materialize the module graph with named files or inline namespace-only
   blocks. Remove obsolete declarations only after their replacements are
   present. One active module owner, no duplicate file/mod.rs, no orphan tests.
   Repoint include macros, packaging and live docs. Run the structural audit
   then the build/test gates after each coherent wave.
5. Verify the actual tests, not just pass/fail: compare baseline and candidate
   discovery names via the ledger and counts. Keep exact model-visible previews
   and wire/ABI contracts. Run supported feature and consumer targets, clippy,
   formatting, FFI and packaging gates, plus actual loader tests if touching
   plugin-facing code.
6. Only after pure extraction is verified, perform any separately requested
   behavior refactor in a separate wave. Functional changes such as precomputed
   typed views, lazy ordered pipelines, regex elimination or collapsing
   genuinely duplicate implementations require their own regression tests. Do
   not combine them with structural relocation.

## Multi-file orchestration

Give workers disjoint semantic families, complete caller/contract maps and a
pinned baseline. The parent owns shared declaration indexes, cross-wave
dependencies and integration. Gate a worker on the output it consumes, not on
unrelated scheduling order. Avoid parallel writers of one file. Run gates in the
actual workspace, not a scratch mirror that hides missing submodule
dependencies. A green library-only check is not a green workspace. A worker's
report is not evidence; inspect the tree and actual commands. Keep the last
green checkpoint and reverse only the recorded wave if needed. Never hard reset
or overwrite an auto-committer's unrelated work.

## Compile-time pitfalls

- A card's candidate layout is a proposal, not an address map: run the
  unary-relation-directory diagnostic on the rows BEFORE the first `mv`. A row
  written `<Context>/<Relation>/<Subject>.rs` beside a `<Context>/<Subject>.rs`
  row (e.g. `Catalog/Entry/Marker.rs` beside `Catalog/Marker.rs`) is the
  anti-pattern the card itself forbids; the correct form is
  `<Context>/<Subject>/<Relation>.rs` (`Catalog/Marker/Entry.rs`). Once the
  files are scattered, every unary directory looks individually defensible.
- A card bullet that enumerates several definitions under one path
  (`Interface/Format.rs` - `Kind`, `Target`, `Outcome`, `Report`) names the
  FAMILY, not a multi-definition file: write the index (the
  `Schema index: this file declares its children and holds no definition.`
  line, one `pub mod` per child, no definition of its own) and give each named
  type its own child file, the shape the sibling `Interface/Manifest.rs` and
  `Interface/Plan.rs` families already have. A behaviour family reads the same
  way - `Function/Format.rs` naming a walk, a dispatch and six passes is ten
  child modules, not one. Record the reading in the handoff: a reviewer who
  diffs the card's path list against the tree sees one file where the card
  named four and reads it as three missing definitions unless the decision
  says the bullet named the family.
- A verification gate that forbids the old path anywhere under the source root
  can force an edit outside the subtree the card calls the only allowed one: a
  sibling crate that imports the moved item must be repointed. Do it and record
  the conflict; keeping the import to stay in scope is a broken build, and a
  re-export at the old path fails the same grep.
- A gate written as a grep over source text is satisfied by the PROPERTY it
  names, never by the spelling it matches. When a card says "`rg 'X'` must
  match only file Y", the intent is that Y is the single owner of that
  behaviour; rewriting an import so the literal disappears
  (`use std::process::Command as C;` -> `use std::process::{Command as C, S};`)
  passes the grep and leaves the duplicate owner in place. Do the real work
  instead: if the remaining sites need something the single owner cannot carry
  (an environment, inherited streams, a working directory), extend the owner so
  it can, then route them through it. When the extension is a new entry point
  rather than a new parameter, name it for what it does differently and say so
  in the module doc - a seam that cannot express the callers it must absorb is
  not a seam.
- The gate reads YOUR OWN PROSE as a hit. A module doc that explains the seam
  by naming the literal (`// ... so std::process::Command appears in one file`)
  fails the same grep it documents, and the failure looks like a code defect.
  Describe the property without spelling the path the gate hunts, and re-run
  the gate after the docs are written, not only after the code is.
- Distinguish "the gate is a proxy I must satisfy" from "the gate is wrong".
  A pre-existing site that predates the gate is still a site: convert it, and
  record any site the gate's pattern cannot see (an aliased import, a differently
  named process wrapper) as a finding rather than declaring the property met.
- Collapsing a unary `<Parent>/Fn.rs` into `<Parent>.rs` needs three repairs
  beyond the move itself: the `::Fn::Fn` tail at every call site becomes `::Fn`;
  a brace-grouped `use crate::X::{A, Moved::Struct::Struct}` only matches a
  literal path rule when the moved module is the first entry, so check every
  group member rather than the whole line; and the child `mod` declarations that
  lived in the dropped `mod.rs` must be written into the definition file that
  gained children. A brace group whose members now resolve through two crate
  roots (`crate::Preview::{Moved::X, Stayed::Y}`) cannot stay one statement -
  split it into one `use` per root, and re-import the moved parent under its old
  local alias (`use crate::Content::Parse;`) so the call sites keep reading
  `Parse::X::Fn`.
- Sweep every kind-name stutter, not just `Fn`. A unary kind directory is
  `Fn/Fn.rs`, `Struct/Struct.rs` or `Enum/Enum.rs`, and collapsing it leaves
  `X::Fn::Fn`, `X::Struct::Struct`, `X::Enum::Enum` at the call sites. A
  `::Fn::Fn` grep misses the type-side ones, which read as ordinary constructor
  calls - `Summary::Search::Struct::Struct::new()` - so run the kind-pair grep
  (`::(Fn|Struct|Enum|Const|Trait|Type)::(Fn|Struct|Enum|Const|Trait|Type)`) AND
  the bare `Struct::Struct` sweep for type positions and struct literals. Then
  check each hit belongs to your family: an unmigrated family legitimately still
  reads `Verified::Struct::Struct`, and rewriting it is a cross-card edit. The
  `X::K::K` -> `X::K` rewrite is valid ONLY where `X/K.rs` was collapsed into
  `X.rs`. Enumerate the `<dir>/<Kind>.rs` files still present under your scope
  BEFORE the sweep: each surviving one is a pair the rewrite must not touch,
  because there `X::K::K` is module -> module -> item and the rewrite silently
  retargets the call at the module. Resolve such a pair by collapsing it, not by
  skipping it: the value takes the subject (`Subject.rs` holding `Enum`) and the
  producer takes the verb (`Subject/Classify.rs` holding `Fn`), so call sites
  become `Subject::Classify::Fn` while `Subject::Enum::Variant` loses one
  segment. A blanket regex cannot tell the two cases apart, so scope it to the
  module names you actually collapsed - and anchor each rewrite on the owning
  path prefix, not on the bare module name. A scoped name is also an INTERIOR
  segment of other families' paths: collapsing `Guard::Fn::Fn` for your own
  `Read/Guard` equally matches `crate::Home::Environment::Guard::Fn::Fn` in an
  unmigrated neighbour, which retargets that call at the module and still
  parses. A whitelist of collapsed names is necessary, never sufficient. The
  foreign hit surfaces as an unexplained `old - new` line in the code multiset,
  so read every such line whose family is not yours before calling the move
  lossless - and sweep the `//` comments too, because the code multiset drops
  them and a collapsed path inside one survives the proof broken.
- A leaf named `Fn.rs` is not proof of one function. The filename names the
  MODULE; the items inside can be several independent definitions (`Entry/Fn.rs`
  holding `After`, `Before` and a shared private `Pair`). Scan every leaf's
  top-level item count before planning the wave, split each extra item into its
  own subject-named file, and give a helper that two of them share
  `pub(super)` - it moves into a sibling module, so the private visibility it
  had beside them no longer reaches its callers. The structural resolvers report
  the missed split only as a stale item path in a `use` (`Entry::Fn::After` once
  the module collapsed to `Entry`), which reads like an import bug rather than a
  missing file. The exception is the TEST battery: when the leaf's items are
  mostly `#[test]` functions plus one private helper, they are one cohesive
  harness, and splitting them changes every test's module path and discovery
  name. Keep the battery whole in `X.rs`, drop the unary facade, and record it -
  scan for `#[test]` before counting items as definitions. Read the leaf's own
  module doc before counting, too: it may already name the reviewed target
  addresses and the family that blocks the split (`Fn/` carrying four items
  "where the house style wants `Guard::FromC`, `Guard::ToC`, `Guard::Error` and
  `Guard::Panic`", blocked on `Hook::Call`). A blocker that names another family
  is resolved the moment that family has been migrated: finish the split at the
  documented addresses, drop the now-false blocker paragraph, and record the
  drop - keeping a note whose premise is gone is worse than dropping it.
- A module-level `const` or private helper that only its own item uses is an
  implementation detail of that item, not a new independent definition: keep it
  in the same file when relocating. The landed cards of this wave already do, so
  splitting one now diverges from the tree and forces `use super::` imports for
  a value that never leaves the file. "Private independent helpers need their
  own semantic key" (step 3) is about helpers several items share, not about an
  item's own constants. Sharing is decided by CONSUMERS, not by the `pub`
  keyword: a `pub(crate)` helper imported by a second module is an independent
  definition even though it is not public, so it moves to `<Parent>/<Name>.rs`
  holding `fn Fn` (its own private helpers travel with it) and both call sites
  read `Name::Fn(..)`. Leaving it inside one consumer makes the other import a
  path through a module that does not own it.
- A facade whose children disperse to different relations never becomes an
  inline block; its module doc moves verbatim onto the item that inherits the
  role - the entry file, or the shared record both producers return. Drop a
  kind-only facade doc ("`X` leaves.") outright: it names no domain concept.
- A patch call that errors while decoding its own response may still have
  applied the edit. Re-read the target before re-applying, or run the sweep as
  an idempotent `str.replace` pass (a no-op once applied), or the retry inserts
  the replacement twice - a duplicate `use` line is E0252, and in a wave of
  hundreds of patches it will not be the one you re-check by hand.
- For a wave of twenty or more mechanical edits, run them as ONE scripted pass
  instead of one patch call per file, and assemble facade merges in that same
  pass rather than hand-writing them - a hand-written merge silently drops a doc
  paragraph or a tab and looks identical to success in review. The mechanics
  (asserted anchors, idempotent guards, brace-depth matching for nested `use`
  groups, `use`-statement-aware alias preservation, the doc-block join and the
  inline-block doc placement) are in `references/scripted-sweep-mechanics.md`;
  read it before writing the script, not after the first silent no-op. When the
  script rebuilds a merged file from a source it split on marker strings, slice
  between the markers in order (`text[start:end]`) and assert each marker occurs
  once; reassembling as `split(a)[0] + split(b)[1]` silently puts the second
  block's head before the first block's body, which reads like a formatting
  glitch and is a lost definition.
- A free function at Parse/Git.rs is Parse::Git::Fn, not Parse::Git::Fn::Fn. A
  method defined in a separate impl file is called through its owning type, not
  imported as a free function.
- A `use` path copied from a neighbouring file arrives with THAT file's arity,
  and the two shapes differ by exactly one segment: an index file (`X.rs`
  declaring `pub mod Y;` and holding no definition of its own) is addressed
  `X::Y::Y`, while a file that holds its own definition is `X::X`. Paste
  `Policy::Policy::Policy` into a module whose target is the definition-holding
  `Interface/Policy.rs` and the third segment resolves to nothing; the reverse
  paste silently drops a real segment and still reads as an ordinary path.
  Resolve the path against the target's own shape - does that file declare
  children, or define the item? - before pasting. A sibling that already
  carries the wrong arity is not precedent: a broken path copied twice reads as
  consistent and survives review, so correct your own path and report the
  sibling rather than matching it (repairing a file the card does not list also
  breaks its "status lists only this card's files" gate). The rule bites just
  as hard when you AUTHOR a family instead of migrating one: a card bullet
  naming `Interface/Release.rs` - `ReleasePlan { Version, Crates, Notes }` -
  means the root file HOLDS the struct (family root with relations), so the
  import is `Interface::Release::ReleasePlan`; writing
  `Release::ReleasePlan::ReleasePlan` because the name repeats reads plausible
  and resolves to nothing, and nothing in the tree contradicts it until a
  build you may not run. Decide index-vs-entry from the root file's own doc
  (`Schema index:` line and no definition of its own = index) before writing
  the first `use`, then prove the family shape mechanically:
  `scripts/rust-static-sweep.py <source root>` resolves every `pub mod Y;`
  against the family-root-vs-index rule and reports the one that lands nowhere.
- A leaf's fn can carry a qualifier instead of `Fn` (`Proxy/Fn.rs` holding
  `proxy_health`), and the leaf's own doc usually says the bare `Fn` is the name
  it wants. Rename it, then give every consumer an import alias back to the old
  name (`use crate::Health::Proxy::Fn as proxy_health;`) so no call expression
  changes: the out-of-scope edit stays one line, and the bodies in other
  families remain byte-identical while their imports move one token.
- A trait impl cannot be split into multiple impl Trait for T blocks. An
  inherent impl can split, subject to private field access.
- A renamed module can shadow a type in another namespace, and a collapsed leaf
  that gains its former sibling as a child collides with the old import alias:
  `pub mod Reason;` beside `use ...::Reason::Enum as Reason;` in one module is
  E0255, because a module and a type alias share the type namespace. Either
  write the qualified type (`Reason: Reason::Enum`) or move that definition out
  of the module whose child has the same name (see
  `references/kind-named-leaf-compile.md`). Distinguish a module from its
  exported Struct/Enum and preserve local use aliases where needed. Do not
  rewrite std/core/alloc names or method turbofish by regex.
- Feature-gated source may disappear from the default check; run separate
  no-default/feature builds and sibling consumer tests.
- Relative includes use the new file location; module imports use the logical
  module graph. Treat docs and attributes as belonging to their item.
- Test files can exist without being declared; compare discovered test
  identities and counts, not a text grep alone. A family harness relocates to
  the context's shared `<Context>/Test/<Family>.rs` battery and is declared
  `mod <Family>;` inside the existing `#[cfg(test)] pub mod Test` block, whose
  own doc stays byte-identical - it is a shared block, and adding a file does
  not license rewording it.
- Keep process-wide tracing initialization, lock ownership, lazy evaluation and
  ordering unchanged. A flaky tracing capture is not justification to alter
  runtime behavior during atomization.
- A pipe to tail can hide the cargo failure exit status; record actual command
  exit codes. A blocked upstream dependency is reported, not patched to fake a
  green gate.

## References

- references/kind-named-leaf-compile.md: compiler rules and exceptions -
  kind-pair collapse, a leaf that repeats its directory, and the `macro_rules!`
  rename carve-out.
- references/scripted-sweep-mechanics.md: the scripted pass that carries a
  hundred-plus-file wave - anchor assertions, nested brace groups, `use` binding
  preservation, doc assembly for merged files, and the one-file-per-item split
  recipes for a multi-const `Const.rs` and a multi-item `Fn.rs`.
- references/alias-sweep.md: historical alias cleanup mechanics; adapt the
  resolved paths to the current semantic ledger, never introduce new aliases.
- references/legacy-directory-atomization.md: retired directory-first procedure
  preserved for legacy diagnosis and prior failure lessons.
- references/no-build-verification.md: how to prove a Rust tree resolves when
  the card forbids `cargo build|check|test|fmt` - the name-resolution,
  coercion and derived-trait checklist, the executable-oracle procedure that
  catches logic defects reading cannot, fetching a crate's published source to
  verify an API, the defect classes a mirror catches, and what reading cannot
  prove.
- scripts/rust-static-sweep.py: the re-runnable sweep for a card that forbids
  the build - `pub mod` resolution by the family-root-vs-index rule, a module
  or fn declared twice in one file, the column limit with the tree-wide banner
  excepted, forbidden tokens, a mandated exact phrase that is absent, and
  delimiter balance. Run it after the LAST edit, not after the first file.
- rust-semantic-migration: authoritative wave, ledger and verification process.

## Local claim-to-test matrix

| Claim               | Evidence source                | Test                         | Pass condition                      | Failure response            |
| ------------------- | ------------------------------ | ---------------------------- | ----------------------------------- | --------------------------- |
| Definition not lost | Baseline/candidate move ledger | Compare independent item set | Every definition accounted for      | Restore missing item        |
| Atomic source       | Item and module inventory      | Review semantic key and kind | One independent definition per file | Split or document exception |
| Behavior preserved  | Baseline suite and fixtures    | Run same targets after move  | Same results and test set           | Reverse or repair wave      |
| Contracts preserved | ABI/wire/public API inventory  | Contract and consumer gates  | No unapproved change                | Block                       |
