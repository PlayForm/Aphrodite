# Finishing the crate root of a carded wave

## When this applies

The last card of a crate wave, scoped to `Source/Library.rs`, `Source/Main.rs`
and the top-level module shape. Earlier cards have landed their families; this
card owns the index, the root files and the leftovers.

## Confirm you are actually last

- The dispatcher may not export `$HERMES_KANBAN_TASK` into the worker shell;
do not depend on it to identify the card.
- The board DB is `~/.hermes/kanban/boards/<slug>/kanban.db` (`HERMES_KANBAN_DB`
/ `HERMES_KANBAN_BOARD`, otherwise the `current` symlink). Query
`select id,status,title from tasks where status!='archived'` and confirm every
sibling family card is `done` before touching a shared root. A family card that
is still `ready` owns its subtree - do not finish it for them.

## Crate root invariants

- `Library.rs` keeps crate docs, the lint gates, the module declarations and
any re-export the tree still needs. Nothing else.
- Count the lint gates that are actually there; do not restore a number from
the card prose. The tree carries four `#![allow]` gates; deleting one is a lint
behavior change.
- Every `pub mod X;` resolves to `X.rs` or `X/`, never both. Every top-level
`.rs` is declared by exactly one root. `Main.rs` keeps one `fn main`, its `mod`
declarations and its wiring.
- `Boot` is binary-private: `mod Boot;` in `Main.rs`, absent from `Library.rs`.
Do not add it to the library to make an inventory line up.

## Named root vs inline

- Match the landed sibling shape. If every context root is a named
`Context.rs` beside its folder, create the named file for a context that lacks
one; `mv Context/mod.rs Context.rs` is byte-preserving and resolves identically.
- Inline a namespace-only node only when its owner already holds an inline
block of that shape, or the node is small. A 50-line doc with sixteen children
inside `Library.rs` stops the crate root from being an index.
- Record the deviation when the card body says "inline into Library.rs".

## "Empty" directories

`find` a directory before deleting it because a card calls it empty. An asset
directory beside `Source` is not a module directory: `BuiltinDirective/` holds
the seven `.md` files consumed by `include_str!` in
`Context/Directive/Embedded.rs` and asserted by
`crates/aphrodite/tests/packaging.rs`, so deleting it breaks the build and the
packaging test. Delete only a directory `find -type d -empty` reports empty.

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
the exact strings repo-wide first, then assert each replacement count; a pocket
of 25 hits across 14 files is typical.
- Gate on `#[test]` count before == after and on no function body or string
literal changing.

## Test-harness exception

Fixture helpers keep their semantic names (`Payload`, `Lock`, `TestState`,
`HeaderValue`). Splitting them into one file per item changes test module paths
and test identities; re-addressing a fixture family (`Support/Payload/Chat.rs`)
is a separate decision. Document the deviation, do not rename mechanically. An
area file holding several `#[test]` functions plus one private helper is one
cohesive harness, not a multi-item definition file.

## Verification without cargo

- `find <crate>/Source -name mod.rs` -> 0
- `check-mod-declarations.py <crate>/Source` -> `missing=0`
- `check-orphan-modules.py <crate>/Source` -> `legacy_mod_rs=0`; an orphan
outside your delta is pre-existing, name it and leave it
- `check-use-paths.py <crate>/Source` -> `checked` in the thousands; every
`FAIL` you leave names another family, and you list them in the handoff
- `find` for kind-named files (`Fn.rs`, `Struct.rs`, `Const.rs`, ...); a
remaining `Macro.rs` holding a `macro_rules!` module is a family decision, not
this card's
- report the cargo matrix as DEFERRED, never as passed
