# Migration card body (ARRT wave)

Skeleton for ONE card of a carded semantic migration: one semantic family, one
crate, one worker. Copy per family and fill the four slots - `<TITLE>`, `<CRATE>`,
`<SCOPE>`, `<MAP>`, `<FAMILY NOTES>`. The block from `## Hard prohibitions` to
`## Ownership` is the shared contract: keep it byte-identical across every card
of the wave, because a worker reads its own body and nothing else, and a card
whose prohibition list differs from its sibling's is the one that commits.

Swap the gates clause only when the wave is authorized to compile; the default
below is the deferred mode (no commit, no build, no verify) because it is the
one that needs stating.

---

# <TITLE>

You are migrating one semantic family of the `<PROJECT>` Rust tree from the
directory-first layout to the Atomic Reverse-Relational Taxonomy (ARRT). The
skills named on this card are already loaded: `rust-source-taxonomy` is the
canonical authority, `rust-module-resolution` the Rust mechanics,
`rust-module-atomization` the structural collapse, `aphrodite-source-relations`
the product ownership map. Read them before the first edit.

## Repository state

- Checkout: `<ABS PATH>`
- Branch `<BRANCH>`, ARRT policy baseline `<SHA>`
- Crate you are working in: `<CRATE>`
- This tree is **mid-migration**: earlier cards of this wave already landed their
  families. Read the tree as it is now. If a path in the map below is already
  gone, an earlier card moved it - follow it to its current address and continue
  from there. Do not restore, revert or re-create a legacy path.

## What ARRT requires

- One independent definition per file. A struct's fields, an enum's variants, a
  trait's required items and a complete trait impl are one definition and stay
  in one file.
- The export is a kind identifier: `Fn`, `Struct`, `Enum`, `Trait`, `Const`,
  `Static`, `Type`, `Union`, `Macro`. Not `ParseGit`, and never a `Fn.rs`
  filename.
- The path carries the name: `Content/Parse/Record/Git.rs` is
  `Content::Parse::Record::Git::Fn`.
- Operation and relation first, subject last, inside the smallest meaningful
  context. Reverse an order only where the relationship is proven by the code.
- The canonical atomic file sits beside its child folder (`Parse.rs` plus
  `Parse/Git.rs`), never `Parse/mod.rs` plus `Parse/Fn.rs`.
- A namespace-only `mod.rs` becomes an inline `mod Node { ... }` block in the
  nearest owning module file; a `mod.rs` that also holds a definition becomes the
  sibling `Node.rs`.
- No kind-only directories (`Fn/`, `Struct/`, `Impl/`, `Common/`, `Helper/`).
- No `pub use`, at any visibility: `pub(crate) use` and `pub(super) use` are
  re-exports too, and a test-support module gets no shim beside its `pub mod`.
  A consumer names the leaf path (`Support::WithCCR::Fn`); a local
  `use ... as ...` alias inside the consumer is the only permitted shortening.
- Preserve exactly: item bodies, `#[cfg]` and feature gates, visibility (never
  widen), doc comments (update only a path reference the move invalidated), every
  string literal, every exported symbol, `#[no_mangle]` / `export_name`, serde
  field names, tool names, tool descriptions, parameter JSON, test names and test
  bodies.

The map below is the intended direction, not a substitute for reading the code.
Verify each row against the actual definitions; where the meaning differs from
the row, apply the skill's rule and record the deviation in your summary instead
of following a wrong mapping.

## Hard prohibitions

- **Do not commit.** No `git commit`, `git add`, `git push`, `git stash`,
  `git reset`, `git checkout`, `git rebase`, `git restore`. An external
  auto-committer sweeps the working tree; that is not yours and needs no action.
  `mv` and `git mv` for relocations are expected and fine.
- **Do not build and do not verify.** No `cargo build`, `cargo check`,
  `cargo test`, `cargo clippy`, `cargo fmt`, no contract-check script, no
  npm/pnpm gate. Compilation is deliberately deferred to a later pass of this
  wave. If you reach for a gate, re-read this paragraph - the gate is out of
  scope, not forgotten.
- **Do not change behaviour.** No logic edits, no statement reordering, no
  refactor, no new abstraction, no dead-code deletion, no comment rewrite, no
  formatting sweep, no dependency or manifest change. This is a relocation and
  naming migration only.
- **Do not touch** the vendored tree, generated bindings, stale snapshots of the
  repository kept for other consumers, scratch/backup directories, build output,
  or any crate's `build.rs` target layout.

## Required reference repairs

1. Every `use` and every fully-qualified path that names a module you moved or an
   item you renamed, across the whole repository: your crate, the sibling crate,
   `tests/`, `examples/`, and bench harnesses. Import lines are the **only** edit
   permitted outside your scope - keep them minimal, one line at a time, never
   reformat the enclosing file.
2. `#[path = "..."]` attributes, `include_str!` / `include_bytes!` relative paths
   (depth-sensitive: recompute after every move), `include!(...)`, and any
   `file!()`-dependent logic.
3. Module declarations. The declarations for your subtree live in your subtree's
   owning file. If your context root file does not exist yet, create it and add
   exactly one `mod <Context>;` line to the crate's `Source/Library.rs`; if it
   exists, extend it. Never reorder, rewrap or reword a declaration outside your
   own context.

## Ownership

- `<CRATE>/Source/Library.rs` is shared: add or remove only the lines naming your
  own subtree and leave every other line byte-identical.
- Two cards never own the same leaf path. If a definition clearly belongs to
  another card's family, leave it where it is and name it in your completion
  summary rather than moving it.

## Scope (yours alone)

`<SCOPE>`

## Target map

| Legacy (relative to `Source/`) | Target (relative to `Source/`) | Note  |
| ------------------------------ | ------------------------------ | ----- |
| `<Legacy/Path>`                | `<Target/Path>`                | <why> |

## Family notes

`<FAMILY NOTES>` - the contract that must survive this family specifically: exact
wire/ABI text, marker bytes, config keys, test harnesses that stay whole, a pair
of definitions that look alike and must not merge.

## Definition of done

This is a structural definition; there is no build gate on this card.

- Every legacy path in your scope is gone or accounted for, and every definition
  in it has one canonical ARRT address with a kind-named export.
- No `mod.rs` remains under your scope.
- `grep -rn` for each old module segment and each renamed item finds no live
  reference anywhere in the repository.
- `git status --short` shows your scope plus import-line edits only.

Close the task with a two-sentence summary: which families moved, roughly how
many files, and any definition you deliberately left for another card.
