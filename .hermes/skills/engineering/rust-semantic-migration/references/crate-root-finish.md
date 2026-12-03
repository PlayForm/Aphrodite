# Finishing the crate root of a carded wave

## When this applies

The last card of a crate wave, scoped to `Source/Library.rs`, `Source/Main.rs`
and the top-level module shape. Earlier cards have landed their families; this
card owns the index, the root files and the leftovers.

## Confirm you are actually last

- The dispatcher may not export `$HERMES_KANBAN_TASK` into the worker shell; do
  not depend on it to identify the card.
- The board DB is `~/.hermes/kanban/boards/<slug>/kanban.db` (`HERMES_KANBAN_DB`
  / `HERMES_KANBAN_BOARD`, otherwise the `current` symlink). Query
  `select id,status,title from tasks where status!='archived'` and confirm every
  sibling family card is `done` before touching a shared root. A family card
  that is still `ready` owns its subtree - do not finish it for them. A query
  that returns plausible rows but none of the wave's sibling cards means you
  opened the root `~/.hermes/kanban.db`, not the active board - read
  `$HERMES_KANBAN_DB` first and use the query result only when the expected card
  ids appear in it.

## Crate root invariants

- `Library.rs` keeps crate docs, the lint gates and the module declarations - no
  `pub use`, not even `pub(crate)`/`pub(super)`. Nothing else.
- Count the lint gates that are actually there; do not restore a number from the
  card prose. The tree carries four `#![allow]` gates; deleting one is a lint
  behavior change.
- Every `pub mod X;` resolves to `X.rs` or `X/`, never both. Every top-level
  `.rs` is declared by exactly one root. `Main.rs` keeps one `fn main`, its
  `mod` declarations and its wiring.
- `Boot` is binary-private: `mod Boot;` in `Main.rs`, absent from `Library.rs`.
  Do not add it to the library to make an inventory line up.

## Named root vs inline

- Match the landed sibling shape. If every context root is a named `Context.rs`
  beside its folder, create the named file for a context that lacks one;
  `mv Context/mod.rs Context.rs` is byte-preserving and resolves identically.
- Inline a namespace-only node only when its owner already holds an inline block
  of that shape, or the node is small. A 50-line doc with sixteen children
  inside `Library.rs` stops the crate root from being an index.
- Record the deviation when the card body says "inline into Library.rs".
- A namespace-only CONTEXT root stays a named `Context.rs` even when the card
  body says "convert a namespace-only context to an inline `mod Context { ... }`
  block". Every landed context root is a pure declaration index (`Health.rs`,
  `ABI.rs`, `Tool.rs`, ...) and the crate root is a flat `pub mod Context;`
  index; inlining one makes it the only inline root in the crate and rewrites a
  shape an earlier card landed. "Extend the shape it already has, never convert
  one shape into the other" overrides that card step - record it as the
  deviation.

## "Empty" directories

`find` a directory before deleting it because a card calls it empty. An asset
directory beside `Source` is not a module directory: `BuiltinDirective/` holds
the seven `.md` files consumed by `include_str!` in
`Context/Directive/Embedded.rs` and asserted by
`crates/aphrodite/tests/packaging.rs`, so deleting it breaks the build and the
packaging test. Delete only a directory `find -type d -empty` reports empty;
sweep depth-first so a parent emptied by its last child goes in the same pass:

```sh
find < crate > /Source -depth -type d -empty -print -exec rmdir {} \;
```

Print every removed path - ten stale relation directories under
`Configuration/`, `Health/` and `Guard/` are typical after family cards moved
their leaves, and the printed list is what proves the sweep hit only those.

## Leftover legacy test pockets

A test tree the family cards left behind still has `X/{mod.rs, Fn.rs}`, where
`Fn.rs` is the area's whole battery. Collapse it the same way as any unary kind
directory:

- `mv X/Fn.rs X.rs` (the leaf already IS the definition file), `rm X/mod.rs`,
  `rmdir X`.
- `mv X/mod.rs X.rs` for a namespace-only node (`Test`, `Support`).
- Drop the facade doc: it is the leaf's first sentence truncated mid-word plus
  `The item lives in \`Fn.rs\`; this facade only declares it.` - no unique
  paragraph, so the leaf block alone survives.
- Rewrite the module depth at every call site: `X::Fn::Item` -> `X::Item`,
  `X::Const::Name` -> `X::Name`, `X::Struct::Struct` -> `X::Struct`. Enumerate
  the exact strings repo-wide first, then assert each replacement count; a
  pocket of 25 hits across 14 files is typical.
- Gate on `#[test]` count before == after and on no function body or string
  literal changing.

### A `#[cfg(test)]` battery facade becomes an inline block

When the owner file already declares `#[cfg(test)] mod Test;` and `Test/mod.rs`
is namespace-only (a doc plus the area modules), the conversion is one edit, not
a file move: replace the declaration with an inline block in the owner
(`Tool.rs`), keep the facade's `//!` block verbatim INSIDE the block above the
first `mod` line (above `mod Test {` it is E0753), and keep every child private
(`mod Catalog;`, never `pub mod`) so the battery does not widen. The logical
path `Tool::Test::Catalog` is unchanged, so test discovery names are unchanged;
`Test/` keeps the leaves and only `mod.rs` is deleted. A
`mv Test/mod.rs Test.rs` beside `Test/` is also legal, but it leaves a
namespace-only named file the parent already declares inline - prefer the inline
block when the gate is already on the declaration.

## Test-harness exception

Fixture helpers keep their semantic names (`Payload`, `Lock`, `TestState`,
`HeaderValue`). Splitting them into one file per item changes test module paths
and test identities; re-addressing a fixture family (`Support/Payload/Chat.rs`)
is a separate decision. Document the deviation, do not rename mechanically. An
area file holding several `#[test]` functions plus one private helper is one
cohesive harness, not a multi-item definition file.

## Verification without cargo

- `find <crate>/Source -name mod.rs` -> 0
- `--audit declaration` -> 0 violations; a missing child file is E0583 and the
  report names the declaration that has no file
- `--audit reachability` -> 0; an unreachable file outside your delta is
  pre-existing, name it and leave it
- `--audit import` -> 0; a violation you leave names another family, and you
  list them in the handoff
- run all three as
  `cargo run --manifest-path Maintain/SourceSchema/Cargo.toml -- --root <crate>/Source --audit declaration,reachability,import`
- `find` for kind-named files (`Fn.rs`, `Struct.rs`, `Const.rs`, ...); a
  remaining `Macro.rs` holding a `macro_rules!` module is a family decision, not
  this card's
- report the cargo matrix as DEFERRED, never as passed
