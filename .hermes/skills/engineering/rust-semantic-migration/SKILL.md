---
name: rust-semantic-migration
description: "Use when migrating Rust modules to ARRT source addresses."
version: 1.1.1
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-semantic-migration
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills:
            [
                rust-module-atomization,
                rust-source-schema-audit,
                parallel-delegation-execution,
                aphrodite-testing-discipline,
                aphrodite-source-relations,
            ]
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

## When to Use

A reviewed map, or an audit's proposed moves, has to become a verified source
relocation: a carded wave, a phase-gated migration, or the repair wave after one
shipped broken. Not for fixing a bug in place, and not for a rename with no
schema behind it.

This skill turns a proposed source schema into a verified move. It is not
authority to change behavior, merge independent items, touch submodules, alter
release identity or push unasked. Orient first. The current Development tree and
its tests are the baseline; the target map is a hypothesis.

## The wave gate - entry and exit

This is the condition of the phase, not advice about it.

**Entry.** A wave may not begin while the tree does not compile. Run
`cargo check --workspace --release` on the exact commit the wave starts from and
require exit 0. A wave that starts on a red tree cannot tell its own damage from
the damage it inherited, and every later "the move was lossless" claim becomes
unprovable.

**Exit.** A wave is not complete until all three are green on the wave's tree:

```sh
cargo check --workspace --release
cargo test --workspace --release
python3 Maintain/check_ffi_contract.py
```

A passing static FFI checker is NOT evidence that the dylib builds: it parses
symbols, it does not compile, and it passes on a tree that cannot produce a
dylib at all. A structural audit is not a build either - zero violations across
declaration, collision, import and reachability means the module graph is
well-formed, never that the tree compiles.

A card that defers the build defers this gate: it must say so in its handoff,
and the next wave's FIRST cards are repair cards with every improvement card
gated behind them. A drained board is not a completed wave.

**The worked example is the ARRT programme that landed this tree.** It removed
1,015 of 2,457 `Source/**.rs` files (41 %) and 43,356 of 2,325,039 source bytes
(1.9 %) - and shipped a tree carrying 49 compile errors, recorded by the repair
wave that followed. Condensation is cheap to measure; atomicity is not. The
ratio is the lesson: a file count and a byte count both read as success while
the tree did not build, and the errors were all addresses - a path that resolved
to the wrong definition or to none.

## Phase 0 - Baseline

Capture repository root, branch, exact HEAD and remote tip, dirty state and
submodule status. In a GitHub/API-only workflow capture the actual branch head
and tree, and use an expected-head lease; report that local build gates are
unavailable rather than calling a remote edit a tested migration. Record target
roots, Cargo metadata, supported features, public Rust paths, C ABI exports,
serialized fixtures, generated bindings, test names/counts, fixture/asset
inclusion paths, and line/file/directory/path-length metrics. For each subtree
in scope record WHICH crate root declares it
(`grep -n "mod <Name>;" crates/<crate>/Source/Library.rs crates/<crate>/Source/Main.rs`):
a binary-root subtree that the map sends into a library context changes crate
ownership, visibility and the feature gate it compiles under, and that belongs
in the ledger as a decision rather than surfacing as a surprise during the move.

A map row that FOLDS one top-level context into another merges their feature
gates, so read the declaration line itself rather than the module name.
`#[cfg(feature = "proxy")] pub mod Configuration;` beside a bare
`pub mod ConfigurationLoader;` means the two compile under different feature
sets, and moving the ungated one under the gated one deletes it from every
no-default build - the bridge crate that depends on this one with
`default-features = false` then loses a module it calls by path, and no resolver
reports it because the declaration it would check is itself gated away. Confirm
against the consumer's `Cargo.toml` dependency line before accepting the row.
When the row is crossed, keep both contexts top-level, ARRT-ify each in place,
and record the deviation in the handoff instead of the merge.

The merge is still legal when the card requires it, and the resolution is to
INVERT the gate rather than drop it: ungate the context root, then put
`#[cfg(feature = "...")]` on each leaf `mod` line that actually needs the
optional dependency - one line per leaf, nothing on a shared parent. Derive the
leaf list from the dependency, not from taste:
`grep -n 'clap::' <context>/**/*.rs` names the modules that cannot compile
without the feature, and everything else in the context is ungated. Then make
the CONSUMER's own command the evidence:
`cargo check -p <bridge-crate> --no-default-features` must exit 0 bare. A green
`cargo check --workspace --release` is NOT evidence here, because workspace
feature unification turns the feature on for the whole graph and hides exactly
the break this inversion can cause. The same probe decides a leaf that has two
plausible homes (`Configuration/Home` vs `Runtime/Home`): they are not
interchangeable when only one of the candidate parents is ungated, so the gate
picks the owner and the semantic argument is secondary. Use .hermes/tmp for
scratch. A detached baseline worktree is a build tree, not scratch: place it
outside the repository and outside `~/.hermes` (the prefetch guard refuses
Hermes-home paths), and initialize its submodules. Never restore an unrelated
dirty workspace or rewind Development to undo a partial migration.

### The corpus, measured - "all Rust files" is not `find -name '*.rs'`

A `find . -name '*.rs'` on this repo answers 5,665 (target, vendor and
node_modules excluded) where the real scope is 1,442, because most of the
difference is not source. Counted after the migration; the ARRT baseline was
2,457 in scope:

| Root                             | Files | Why it is not in scope                     |
| -------------------------------- | ----- | ------------------------------------------ |
| `crates/aphrodite/Source`        | 1,196 | core crate - in scope                      |
| `crates/aphrodite-hermes/Source` | 246   | adapter crate - in scope                   |
| `.hermes/tmp/*`                  | 4,065 | scratch backups of earlier `Source/` trees |
| `bench/corpus`                   | 1     | a benchmark fixture, not a definition      |
| `vendor/`                        | -     | vendored dependency tree - never           |
| `plugins/aphrodite`              | -     | generated bindings loader, not Rust        |
| `target/`, `node_modules/`       | -     | build output                               |

`Site/Module/Aphrodite` used to hold a 478-file stale snapshot of this repo; it
is gone from the tree and no count above includes it.

Count per root and print that table, exclusions named, before a card exists.
Relocating a stale snapshot or a scratch backup is damage wearing a migration's
name: the snapshot's paths are what the site renders, and the backups are the
rollback material for the wave you are about to run. "Except vendor" means "the
source tree" - naming the other exclusions lets the person overrule one instead
of finding it in a diff.

Then histogram the basenames, because that table is the real work estimate and
it is not the one the tree suggests:

```sh
find crates/*/Source -name '*.rs' -exec basename {} \; | sort | uniq -c | sort -rn
```

Measured on the pre-migration baseline (the landed tree has zero `mod.rs` and
zero kind-named files): 1,097 `mod.rs`, 670 `Fn.rs`, 141 `Struct.rs`, 96
`Enum.rs`, 59 `Const.rs`. A tree in that shape is MOSTLY atomic at the leaf -
the wave is facade dissolution (`mod.rs` to inline `mod`, `X/Fn.rs` to `X.rs`)
plus kind-renaming of items and their call sites, NOT wholesale family
transposition. "Mostly" is load-bearing: `<X>/Fn.rs` names the MODULE, not the
item, so one leaf can hold several independent functions (`Entry/Fn.rs` with
`After`, `Before` and a shared private `Pair` is three files, not one). Count
top-level items per leaf before sizing the card - one regex over the dump
(`^(pub\S*\s+)?(fn|struct|enum|const|static|type)\s+`) prints every multi-item
file in a single pass, and the test tree is the only expected multi-item family.
Size and card the phases from the histogram PLUS that scan, not from the
directory listing: the histogram tells you where the edits are, the scan tells
you how many files each one becomes.

## Phase 1 - Classify before moving

Inventory definitions rather than counting files. Identify free functions,
types, constants, statics, trait impls, inherent methods, tests, module-only
files, inline modules, generated code, non-Rust assets and multiple crate roots.
Read bodies, caller paths and feature gates. Create one ledger row per
independent item (including a private item); a module-only index has its own
structural row and no item key. Keep a permanent mapping from baseline
definition identity to proposed address through every intermediate phase.

Read the corpus in one pass, not one file per turn. A `terminal` or
`execute_code` call whose output exceeds the proxy's threshold comes back as a
single retrieval marker, so reading 80 files one at a time costs 80 retrievals.
Dump the whole subtree into one scratch file with a `//===FILE=== <relpath>`
header per file, read that once (one marker, one retrieve, the entire family in
context), and keep the dump as the pre-move baseline for the line-multiset proof
below. Build that dump with one `find ... -exec cat` pass and a `//===FILE===`
header per file; the skill ships no script for it.

Use references/move-ledger.md. No two unrelated definitions may target the same
case-folded path. A file with multiple independent definitions expands to
multiple rows; do not conceal that in a net count. Repeated names are not
duplicates. Deduplication of behavior, if requested, belongs in a separate logic
refactor with its own tests.

Reject a proposed move if it changes external wire/ABI identity, crosses a
feature boundary, expands public visibility, loses a private field, breaks the
test contract, or changes the public Rust API without an explicit decision.
Classify each as unchanged, migrated, blocked or documented exception. The
reviewed mapping must be injective for item keys.

A target row that repeats its own parent (`Context/Script/Script/Struct.rs`) is
the map generator restating the context, not a semantic distinction: collapse
the subject onto the context root (`Context/Script.rs` beside
`Context/Script/Child.rs`) and record the deviation from the row in the handoff,
instead of building the stutter and defending it later.

## Phase 2 - Collapse structural duplication

First remove unary kind directories with their canonical atomic file, e.g.
Path/Classify/Fn.rs -> Path/Classify.rs. Preserve body, docs, cfg, visibility
and external identifiers; rewrite references, child declarations and file
includes. Before planning a depth recomputation, confirm the family actually
OWNS the `include_str!` / `include_bytes!` / `#[path]` the card attributes to
it: a card that says a module embeds payloads may be describing the sibling
crate (`aphrodite::Context::Directive::Builtin::Fn()` reading `.md` files
compiled into `crates/aphrodite/Source/`, with no `include_str!` anywhere in the
hermes family that provisions them). Grep the scope for the macro first; if it
is not there, record the stale note in the handoff instead of inventing a path
to recompute. Do not split one trait impl. Move named module files beside their
child folders where needed. For a namespace-only facade, move its declarations
and attributes into an inline module in the nearest logical owner when
practical; preserve documentation. Delete the old file only when every
declaration is represented exactly once. Verify the structural delta and build
the affected target plus consumers before the next wave.

A scripted pass must write the CONTEXT ROOT one directory higher than its
children: `Source/Session.rs` sits BESIDE `Source/Session/`. A helper handed the
subtree path and told to join `"Session.rs"` lands the root at
`Source/Session/Session.rs`, and the declaration resolver then reports the root
itself missing (`E0583 Library.rs  mod Session; -> missing Session.rs`) while
every child reads as an orphan - the same report a genuinely broken graph
produces. Derive the root from the crate `Source` path, and `test -f`
`Source/<Context>.rs` before running the resolvers.

A scripted wave must be able to prove it ran to the END, not just that it
started. `set -e` plus a cleanup step is the trap: `git mv` leaves the source
directory tree behind, so the `rmdir` that follows a batch of moves fails on the
first non-empty parent and `set -e` exits before the remaining moves and before
the completion echo - the script reports nothing, part of the batch landed, and
the next command reads the half-moved tree as a different bug. Put cleanup last,
and end every wave script with an explicit `echo <MARKER>` that the caller gates
on; a missing marker is a partial application to reconcile against `git status`,
never a failure to re-run. Drive the file list with
`find <paths> -name '*.rs' -exec perl -pi -e '...' {} +` rather than
`mapfile`/arrays - macOS ships bash 3.2, where `mapfile` does not exist and the
script dies on its first line with every rewrite untouched.

Order the sweep list so an ALIAS rule runs before the generic one it feeds. A
generic `Registry::State::Store -> Registry::Store::Static` also matches the
`Registry::State::Store,` inside a brace group, so a later
`State::Store, -> Store::Static as Store,` rule finds nothing left to match and
the file imports `Static` while the body still calls `Store.` - an E0425 no
resolver can see, because the path they check is valid. Put the aliasing form
first, or verify every `X::Store::Static` / `X::Const` site carries
`as <OldName>` wherever the old name survives in a body.

## Phase 3 - Transpose semantic families

Operation/relation first, subject last, inside the smallest meaningful context.
Start with one bounded family (Git status or tool schema/registration are good
candidates); never rewrite the whole tree by reversing strings. Where a
collision occurs, distinguish actual concepts (record versus parse, class versus
classify). An occupied target address is not automatically a collision: read the
occupying file first. If it already consumes the very type you are moving
(`Session/Turn/Fn.rs` taking `&mut State::Turn::Struct`), the two are one domain
split across two legacy roots - the move is a MERGE into the existing node
(`Session/Turn.rs` beside the existing `Session/Turn/Fn.rs`), and the deviation
from the map row goes in the handoff. Merging is what keeps the occupant's own
imports repairable instead of forcing a second address for the same domain. Move
the complete dependency closure, including associated impls, tests, consumers
and module declarations. Cross-crate consumers must be part of the same
transactional wave. Introduce no `pub use` of any visibility - `pub(crate) use`
and `pub(super) use` are the same statement - and repoint each consumer at the
leaf path in the same wave. Preserve existing published compatibility until the
migration's API policy explicitly permits removal.

## Phase 4 - Validate and publish only when authorized

Structural checks: one owner per namespace, no unresolved declarations, one
canonical target per independent item, no stale references in live docs, scripts
or tests, same assets and target roots, no new kind-only directories or
synthetic facades. Review the resolved Rust graph, not a filename regex. Report
actual deltas including added files when strict atomization splits multi-item
files. See rust-source-schema-audit.

### Proving a move preserved bytes in a dirty wave

In a carded wave the working tree already carries earlier cards' uncommitted
edits, so `cmp <(git show HEAD:<old>) <new>` reports DIFF for every moved file
and proves nothing about your move. Snapshot the bytes before the move (`cp`
into `.hermes/tmp/`) and compare against that snapshot, or diff against HEAD and
confirm every hunk is an edit you did not make. Name the baseline you used; an
unexplained "identical to HEAD" claim is false in this tree.

The cheapest whole-subtree proof is a line multiset, not a file diff. Collect
every non-blank, non-`//` line from `git show HEAD:<legacy tree>` and from the
new tree, then print `old - new` and `new - old` as counters. Every surviving
line must be a rewrite you can name - the `::Fn::Fn` collapse, a dissolved
`pub mod Fn;`, a `use` path, an item rename, a doc line you re-addressed. An
unexplained function body or string literal in `old - new` is a lost definition.
This catches what a per-file `cmp` cannot, because after a wave the files no
longer correspond one-to-one (46 legacy files became 26), so there is no pair
left to compare.

A `-` line that is a bare method call (`.unwrap()`, `.into_raw()`, a chain
continuation with its leading `.`) is RE-TYPING damage, not a rename: when a
body is retyped rather than moved, the dot or the receiver silently drops and
the matching `+` line in `new - old` is the same text without it. Restore those
lines from the snapshot instead of explaining them as part of the move - a
single missing `.` is a compile error no resolver reports and a deferred-build
wave ships. The snapshot is also what makes the verdict possible at all on a
one-file scope, and its LOCATION follows the card's prohibitions: a card that
forbids writing `.hermes/tmp/` still needs the baseline, so copy to the agent's
own scratch directory and name that path in the handoff.

A surviving declaration line in `old - new` is a defect, not a rename.
`pub mod Child;` with no counterpart in `new - old` means a child declaration
was dropped rather than dissolved: the new leaf is orphaned, no resolver reports
it, and the parent still compiles because the file is simply absent from the
graph. A hand-built merged file that gains `Middleware.rs` but not
`pub mod Middleware;` is the common case, and the multiset is the only gate in a
deferred-build wave that sees it.

The multiset deliberately drops comment lines, so it proves bodies and string
literals and is BLIND to docs: a merge that drops a whole `//!` facade paragraph
leaves `old - new` empty. Prove docs with a second multiset over the `//!` and
`///` lines. Drop the `//===FILE===` headers first when that pass runs over a
dump rather than a tree walk - they start with `//` and arrive as a page of
"lost" doc lines naming every legacy file. Attributes ARE meaningful lines, so a
retyped `mod` list that loses a `#[cfg(test)]` gate does surface - read every
attribute line in `old - new` before dismissing it as noise.

Assert the baseline actually loaded before reading the verdict.
`git show HEAD:<path>` is ALWAYS repo-root-relative, while
`git ls-tree -r HEAD .` run from a subdirectory returns cwd-relative paths - so
a script that `cd`s into `crates/<crate>/Source` and feeds its own `ls-tree`
output to `git show` gets every read refused, an EMPTY old counter, and a
verdict of `old - new = 0`: a perfect lossless move proved against nothing. The
tell is the other side of the diff, a large `new - old`. Print the legacy files
actually read beside the planned count, and refuse to report unless they are
equal and the old line total is non-zero; treat `old - new == 0` next to a
non-empty `new - old` as a broken baseline, never as a pass.

The mirror failure is on the CANDIDATE side. A new-file list built by walking
only the scope directories misses every `Node.rs` that sits BESIDE its `Node/`
directory (`Terminal.rs`, `ToolResult.rs`), so the new counter is short and the
verdict reads as a large `old - new` against an EMPTY `new - old` - the same
broken proof from the other end. Collect the candidate set as `walk(dir)` PLUS
`dir + ".rs"` for each node, print the new file count beside the old, and treat
an empty `new - old` as a broken candidate baseline. The candidate set must be
`walk(dir)` PLUS `dir + ".rs"` for each node, and its count must equal the
auditor's file total for the same roots - a hand-rolled `os.walk` is exactly the
short-candidate-set failure, and it fails silently because the only symptom is a
`-` list of lines you know you never edited.

An empty `new - old` is only the loudest form of that failure. A wave that also
renamed items or collapsed kind tails keeps `new - old` non-empty, so the
shortfall hides behind legitimate rewrites and the proof reads as a long
`old - new` of lines you never edited. The tell is CONTENT, not emptiness:
`old - new` containing the moved item's own unchanged body - its `use`
statements, its `fn` signature, the literal it returns - means the candidate set
is missing that item's file, not that the item was lost. Check the arithmetic
before the content: print `len(old_files)` beside `len(new_files)` and compare
both with the planned inventory, because a scope walk that reports one new file
fewer than the plan has already told you which file it dropped.

Scope the doc multiset to the same file set as the code multiset and expect
false drops. A namespace-only facade's `//!` block lands in no moved leaf - it
lands in the parent declaration index (`Source/Transport.rs`) as an inline
`mod X { ... }` block - so a multiset over the moved subtree alone reports it
missing. Widen the comparison to the index files you edited, or list each such
line in the handoff as relocated rather than lost. The same applies to a facade
one-liner you deliberately dropped because the leaf's doc already carries it,
and to a sentence the move falsified (`The item lives in \`Const.rs\`` once the
item lives in the file that declared it).

A third false drop is INDENTATION. A facade's `//!` lines that land inside an
inline `mod X { ... }` block gain a leading tab, so a strict line multiset
reports every one of them missing while the block holds them verbatim - 30 of 32
"lost" doc lines in one wave were this. Strip leading whitespace from both sides
before concluding a doc line was lost, and keep the strict comparison for the
verdict so a genuinely reworded or re-addressed line still surfaces. The two
lines that survive the strip are the move's real doc edits; name them.

Two baselines, and they disagree: the WORKING TREE is the source of truth for
content, HEAD is the source of truth for originality. An earlier card may
already have edited a file inside your scope - fixing a cross-family path in
place before you moved it - so moving the working-tree bytes is correct while
those same lines show as unexplained against HEAD. Attribute every `old - new`
line to either your own declared rewrite or an earlier card's landed edit before
calling the move lossless; a line that is neither is a stop.

A card's definition-of-done line "`git status` shows your scope plus import-line
edits only" is unachievable mid-wave: the tree already carries every other
card's uncommitted work, so the status list is the whole wave and proves nothing
about your card. Prove your own scope from your own delta instead - the target
file inventory, the line multiset, and the assert-counted replacements you
applied (each out-of-scope edit should be one exact string swap in a file you
can name). Report the wave-wide dirty state as expected, never as evidence about
your card.

An ARRT context created by an earlier card is often still UNTRACKED.
`git diff HEAD` then shows only the deletions and `git status --short` collapses
the whole `Source/Content/` directory into a single `??` line, so a scope filter
such as `git status --short -- Source/Content/Parse` reports nothing and the
work looks lost. Confirm with `git ls-files -v <path>` (empty output =
untracked) and `git status --short -uall` before concluding a file was left
unchanged. A pathspec that names the DIRECTORY never matches the sibling file
either: `git status --short -uall -- Source/Tool/Register` lists the leaves
under `Register/` and omits `Source/Tool/Register.rs`, so the new root file
looks uncreated while its children are all there. Pass the file path as well, or
filter the unscoped `-uall` output.

The same applies to the shared root you just edited: a context root file created
by an earlier card (`Source/Transport.rs`) is untracked, so `git diff -- <root>`
prints nothing even after your inline-block insertion landed. Read the file to
confirm the edit; never re-run the insertion to "make it take", because a second
`pub mod Body { ... }` block beside the first is E0428 in a file whose correct
content git cannot restore for you. The same silence covers an out-of-scope
REFERENCE repair: when most of the files you edited were created untracked by
earlier cards, `git diff --stat` lists only the tracked minority and the change
looks half-applied. Verify a reference repair by reading the line, not by the
diff.

A reference sweep must find nothing, so a shell search that exits 1 means no
matches and is the PASS condition. Print `rc=$?` beside each sweep and read 1 as
clean, 0 as a hit to repair, 2 as a real error - never invert them. Use
`search_files` for interactive lookup; use the shell sweep only where its exit
status is itself the evidence, and scope it to `crates/ bench/ Maintain/` with
`--include='*.rs'` - a `grep -rn` from the repository root walks `vendor/`,
`Site/` and `.hermes/tmp/` and hits the command timeout before it prints
anything, which costs a turn and proves nothing. The scope alone is not enough
on an external-volume checkout: `grep -rn <sym> crates/ bench/ Maintain/`
without the include filter still timed out at 180 s over the same tree, because
the sweep reads fixtures and corpora it cannot match. The exit-1 evidence only
eeds Rust sources, so filter to them and treat a timeout as "no evidence", never
as "no matches".

A sweep for the old module name still hits preserved test names and a prose
family name, and that is the PASS state, not a leftover: test identities are a
contract, so report "only the preserved test name and one prose mention" instead
of renaming a test to make the grep clean. The same holds for comment-only path
references in files outside your scope: when the card permits import-line edits
only, a stale `Resolve::Expand::Fn` in another family's `///` or `//` is not
yours to fix - enumerate the files in the handoff so the next pass can sweep
them, and say plainly that none of them affects compilation. Editing them is a
scope violation, not thoroughness.

Compile and test separately (root of the actual checkout; record command, cwd,
commit/tree, feature set, exit status, test count and blocked dependencies):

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

A red clippy row is the one line of that matrix that lies about its size:
`cargo` aborts the remaining targets once the first one fails, so the reported
diagnostics cover only the targets it reached - a crate's lib test can hide its
own examples, its integration tests and every other workspace crate. Fix the
visible batch, re-run, and force the package's whole target set with
`cargo clean -p <crate>` before calling the gate green, because a re-run that
only prints `Finished` can be serving cached verdicts. `repo-formatting-gates`
carries the full rule set.

**An instruction not to build does not delete this phase - it defers it.** When
the person says the wave must not commit, build or verify, every card carries
that prohibition verbatim, the wave ends structurally consistent but UNVERIFIED,
and the handoff says so instead of letting a clean board imply a green tree.
Read such a prohibition as the build/test/format gates it enumerates, not as
silence on evidence: the read-only resolvers, the line multiset and the
stale-path sweep change nothing, stay in scope, and are what makes the handoff
honest. Say which gate was DEFERRED; never write that the tree was verified.
Phase 4 then belongs to one named follow-up card (or the next session) that runs
the matrix above and reports before anything else touches the tree. A migration
of a few thousand files without a compile is not a smaller migration, it is a
larger debt: the first `cargo check` is where the slips surface, and it must be
run by someone who expects to find them.

A drained board is not a completed wave, and this is the specific state to test
for before opening the next one: every card `done`, the working tree clean, the
ledger complete, and `cargo check` red. It happens whenever each card was scoped
structurally and the one card that owns the build was never created - the board
reads finished because nothing failed, and the debt is exactly the deferred
matrix. Before the next wave starts, run the matrix and require it green; if it
is red, the next wave's FIRST cards are repair cards and every improvement card
is gated behind them. A green static FFI checker is not evidence the dylib
builds: it parses symbols, it does not compile, and it will pass on a tree that
cannot produce a dylib at all. references/post-migration-repair.md carries the
four error kinds a mechanical relocation leaves, the dominant
namespace-collision family, and the baseline-equivalence procedure that proves
behaviour survived.

"Structurally consistent" is still a claim you have to earn without cargo. After
the moves and before the handoff, run the auditor over BOTH Source roots:

```sh
cargo run --manifest-path Maintain/SourceSchema/Cargo.toml -- \
	--root crates/aphrodite/Source \
	--root crates/aphrodite-hermes/Source \
	--audit declaration,collision,import,reachability
```

Require `Total: **0**` WITH the header counters present (measured on this tree:
1,442 files, 1,580 modules, 2,055 definitions, 1,438 declarations, 3,316
imports, 1,598 body paths). The counters are the evidence - a zero without them
is an empty run, and a zero whose file count falls short of the inventory is a
scope that never loaded. Exit 1 is a violation, exit 2 a malformed command line.
Read the violations by owner: a path in another card's family is that card's
in-flight work, name it in the handoff and leave it alone; a path in your
subtree is yours to repair.

A violation whose path ends at an item the module never literally declares is a
documented blind spot, not a break: an item-level `macro_rules!` export
generator (a `stateful!`-style shape) produces the `fn` at expansion time, so
the parser sees no such item. Confirm by grepping the module file for the symbol
and finding it as an invocation argument (`grep -n '<Symbol>' <Module>.rs` ->
`\t<Symbol>,`) before treating it as a stale path; name it in the handoff as a
macro-generated export rather than "fixing" the import, because the symbol is
real to the compiler, to cbindgen and to every host that calls it.

Re-rooting a brace group is the usual import break: rewriting
`use crate::{Resolve::X, Session::State::Struct}` into
`use crate::Session::{...}` without stripping the member's own `Session::`
produces `crate::Session::Session::State::Struct`, and the `import` audit
reports it because the doubled segment resolves to nothing. Repair it from the
target's CURRENT address - read the occupying file for the real item name -
instead of re-rooting the old string, and repair it even though the family
belongs to another card: the file is in your scope, so a stale import in it is
yours, which is exactly what the card's "import lines are the only edit
permitted outside your scope" licenses. A path left in your subtree can carry
two stale segments at once, a relocated family plus a collapsed kind dir
(`crate::Proxy::Compress::Chat::Outcome::Struct::Struct` where `Compress` is now
`Transport::Compress` and `Outcome/Struct.rs` is now `Outcome.rs`).

End every facade-collapse pass with the inventory assertion that
`find <scope> -name mod.rs` lists nothing, or only a context root you
deliberately kept as `mod.rs` (the landed tree keeps none - a namespace-only
root is `Hook.rs` beside `Hook/`). The `declaration` audit resolves the graph,
and the file count is the cheaper gate that catches the `X.rs`/`X/mod.rs` pair:
that pair is E0761 and the audit reports it, where the old Python resolver could
not.

A forgotten inline-block conversion surfaces as a `declaration` violation rather
than a lost file: when a `pub mod Render;` survives in the file that was
supposed to absorb `Render` as an inline block, the missing `Render.rs` is the
report, and the fix is to write the block, not to restore `Render.rs`.

The audit does not substitute for a compiler: run it, then report the cargo
matrix as deferred, never as passed. Reconcile the count too:
`git status --short | grep -c '^ D <your-subtree>'` must equal the definitions
you moved plus the facades you deleted, because a shortfall is a file
overwritten rather than relocated.

Read a `reachability` violation by owner before treating it as your break. A
BINARY root file is not an orphan: `Bin/SetupHelper.rs` is declared by the
binary's own `Main.rs`, and the auditor reads target roots from the crate
manifest, so it is a structural entry and it survives every card of the wave
unchanged. Likewise a `facade`/`legacy_mod_rs` count belongs to the WAVE, not to
your card: a card that dissolved its own facades still sees the families no card
has reached yet. Only a path under your scope is yours.

Run the repo's real packaging tests, bindings regeneration/drift checks, plugin
tests and live round-trip through the actual loader per
aphrodite-testing-discipline. Inspect script arguments and current CI before
invoking. Compare discovered test names (normalized through ledger when module
paths change), counts, fixture bytes, symbol list, API/wire output, and package
contents. Do not conflate an unrun command with a failed command. A remote
docs-only commit needs docs/manifest verification, not a claim that this source
migration has passed.

## Delegation and failure recovery

Assign disjoint semantic families plus explicit ownership of shared module
indexes and call sites. The parent owns shared roots and final integration. Give
each worker baseline, complete map for its slice, external callers, allowed
files, gates, and expected output. Do not let two agents concurrently rewrite
the same facade or cross-crate path. Gate by actual dependencies, not scheduling
convenience. Verify the worker's actual tree, not its report. Capture the last
green checkpoint; if a wave fails, repair it or reverse only its recorded
changes. Never hard reset a moving branch or overwrite other workers. Do not
delete user work. Keep one reviewable, behavior-preserving change per wave and
follow the repo's publication boundaries.

## Local claim-to-test matrix

| Claim                      | Evidence source         | Test                                     | Pass condition                   | Failure response     |
| -------------------------- | ----------------------- | ---------------------------------------- | -------------------------------- | -------------------- |
| Lossless relocation        | Item move ledger        | Baseline/candidate identity comparison   | Every item accounted for         | Restore missing item |
| No hidden target collision | Destination plan        | Exact and case-folded path scan          | Unique paths per item            | Reclassify           |
| No test silently lost      | Test discovery baseline | Compare normalized names and counts      | Equal set or approved delta      | Restore declarations |
| Consumer contracts intact  | Cargo/ABI/wire baseline | Full target matrix and real plugin tests | Same contracts and passing gates | Repair or block      |
| No uncontrolled mutation   | Git baseline            | Compare changed paths                    | Only approved scope              | Stop and reconcile   |

## Map

- [Move ledger](references/move-ledger.md) - one row per independent item, the
  identity-to-address mapping that survives every phase, and the collision
  checks.
- [The source-schema auditor](../rust-source-schema-audit/references/source-schema-auditor.md)
    - `Maintain/SourceSchema`, the `syn` tool that answers declaration,
      collision, import and reachability in one pass and exits non-zero on a
      violation. It replaced the four Python checkers this skill used to ship;
      they are deleted, not deprecated, and a wave must not reintroduce them.
- [Migration card](templates/migration-card.md) - the body skeleton for one card
  of a carded wave: scope, target map, the no-commit/no-build prohibitions,
  reference repairs, ownership of shared roots, and a structural definition of
  done. Copy it per family; keep the shared block byte-identical across cards.
- [Crate-root finish](references/crate-root-finish.md) - the last card of a
  wave: confirming you are last from the board DB, the crate-root invariants,
  named-root vs inline, "empty" asset directories, leftover legacy test pockets,
  the test-harness exception, and the no-cargo verification set.
- [Post-migration repair](references/post-migration-repair.md) - the wave that
  runs when a relocation shipped and the tree does not compile: the four error
  kinds and their order, the module/alias collision family, the embedded-asset
  depth trap, the repair-card programme shape, and proving behavioural
  equivalence against the pre-migration baseline with a detached worktree.
