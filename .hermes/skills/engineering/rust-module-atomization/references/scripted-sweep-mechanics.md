# Scripted sweep mechanics

A wave of twenty or more mechanical edits is ONE scripted pass, not one patch
call per file. The script is also the record of what changed: it prints one line
per file with the anchor it matched.

## The pass

- Replace on the exact old string and assert the match count equals what you
  expected. The assertion turns a stale anchor into a loud stop; a silent no-op
  looks exactly like success.
- Treat "new string present, old string absent" as already-applied rather than
  an error, so a re-run after a half-failed batch is safe.
- Collect every anchor failure, print them, and exit non-zero BEFORE writing
  anything. A batch that half-applies and then stops leaves a tree you cannot
  attribute line by line.
- Print one line per file with its anchor, and each assembled file's byte length,
  so a truncated assembly is visible in the batch output.
- A `patch` call that errors while decoding its own response may still have
  applied the edit. Re-read the target before re-applying, or the retry inserts
  the replacement twice - a duplicate `use` line is E0252.

## Nested brace groups: match depth, not `[^}]*`

A regex `State::\{([^}]*)\}` stops at the first `}` and silently skips every
group that contains a nested one:

```rust
use crate::{
	PollWorker::Check::Fn::Fn as Check,
	State::{
		Identity::{Command::Struct::Struct as Command},
		Struct::AphroditeState,
	},
};
```

Scan forward with a brace-depth counter from the opening `{` instead, and guard
the rewrite on the group BODY containing a marker you own
(`Struct::AphroditeState`, `Marker::Entry::Struct::Struct`). The guard is what
stops you rewriting another crate's `Proxy::State::{...}` or
`Debug::State::{...}`, which look identical to a root-relative `State::{...}`
group once the line is read in isolation.

## The terminal segment of a `use` member IS the binding

Rewriting `crate::State::Struct::AphroditeState` to
`crate::Session::State::Struct` inside a `use` statement silently renames the
local binding from `AphroditeState` to `Struct`, and every body identifier that
used the old name becomes E0425. The sweep has to know whether the occurrence
sits in a `use` statement:

- inside a `use` (single-line, or a multi-line group opened by `use ... {` and
  closed by a line ending `;`): emit `...::Struct as AphroditeState`
- anywhere else (a type position, a turbofish, a `::default()` call): emit
  `...::Struct` with NO alias, because there is no binding to preserve

Track the `use` state per line: set it on a line whose stripped text starts
`use `, clear it on a line ending `;`. That covers every brace-group shape in
this tree, including a group whose members resolve through two crate roots.

## Doc blocks when two files become one

`facade_doc + "\n" + leaf_doc` glues the facade's last `//!` line directly onto
the leaf's first, so two paragraphs describing the module read as one run-on.
Join with a `//!` separator line:

```
//! ...facade doc...
//!
//! ...leaf doc...
```

Which facade doc survives follows rust-module-resolution: a unary kind facade
drops its one-line summary (the leaf's `///` is a superset); a substantive
facade doc is kept above the leaf's own `//!`; a facade whose first line is
verbatim the leaf's title is dropped entirely rather than duplicated.

## An inline namespace block takes its doc INSIDE the body

A dissolved `mod.rs` that becomes an inline block keeps its `//!` doc, but the
doc belongs inside the block:

```rust
pub mod Entry {
	//! The inline store's entry-count bound.
	//!
	//! Separate from the byte budget (`super::Budget::Const`) ...
	pub mod Cap;
}
```

Above the `pub mod Entry {` item the same `//!` lines are E0753 (inner doc in
item position); above the item you would need `///`, which changes the doc kind
the facade had. Inside the body preserves it verbatim and is the only form that
is both legal and faithful.

## Order of replacements

Apply the most specific path first and the bare form last: `crate::State::X` and
`aphrodite::State::X` before a root-relative `State::X`, and a longer member path
before the shorter one it contains. A shorter rule applied first consumes the
prefix and leaves the longer form unrecognisable, which then silently skips the
rewrite instead of failing loudly.

## Verify after the pass

Re-run the grep that motivated the pass and require an empty result, and re-run
rust-semantic-migration's `check-mod-declarations.py` at the CRATE ROOT: a
scripted pass creates module declarations as fast as it creates files, and a declaration whose file never got written is E0583 that no anchor assertion
catches.

## The doc extractor stops at the first item

A `split_doc`-style helper that returns the leading `//!` block returns ONLY the
module doc: every `///` item doc lives in the body. An anchor written against a
`///` line therefore matches 0 times when applied to the doc variable - the
assert fires, which is the good outcome, but the temptation is to drop the
anchor instead of moving it to the body. Split the header into `//!` lines and
`rest`, apply `//!` anchors to the first and `///` anchors to the second, and
never widen an anchor to a substring that happens to appear in both.

## Declarations come from the facade, not from memory

Build the merged file's child `mod` list by reading the facade's own `mod` lines,
not by retyping the names. A retyped list drops the annotations attached to
them: `#[cfg(test)] pub mod Guard;` becomes `pub mod Guard;` and the gate is gone
with no anchor to fail on. When the list must be reordered (alphabetical in the
landing tree), sort the lines you read rather than the names you remember, and
carry each line's preceding attribute with it.

## A renamed module at the HEAD of a brace group is a different string

Full-path rules (`Session::Engine::Apply::Fn::Fn`) never match the group form,
because the head is the module that was renamed:

```rust
Session::Engine::{
    Apply::Fn::Fn as ApplyPlan,
    Assess::{Enum::Enum as Assessment, Fn::Fn as Assess},
}
Format::{Entry::Fn as Marker, Registration::Guard::Fn::Fn as Serialise}
```

After the full-path pass, grep the moved subtree for the bare kind pair and
repair these by hand: the group head moves to the new module name and the
members lose one kind segment. A repo-wide bare `::Kind::Kind` grep is useless
as a signal - it returns thousands of lines from families other cards have not
migrated yet - so scope it to your subtree plus the call sites you enumerated,
and read the count per file, never repo-wide.

## A failed anchor aborts before any write - and never via `SystemExit`

Stage every rewrite in memory, assert every anchor, and write only after the
whole batch has passed. When the pass runs inside `execute_code`, a
`raise SystemExit` (or `sys.exit`) kills the kernel: the call returns empty
output, the files already written stay on disk, and the tree is left neither old
nor new. Raise a normal `Exception`, catch it per file, collect the messages,
print them, and stop; the kernel survives and the half-applied batch is visible
instead of silent.

## A `grep` for `Proxy::Family` misses brace-grouped outside references

An outside consumer reaches a moved family through
`use crate::Proxy::{ ... Family::X ... }`, where the family name is not preceded
by `Proxy::`. A sweep keyed on `Proxy::Family` reports clean while those sites
stay stale, and the compile error lands in a file outside the card's scope. Run
`check-use-paths.py` at the CRATE ROOT and repair every `FAIL` that names a
module you moved, even when your own grep exits 1; the resolver reads the
`use` tree, the grep reads a string.

## Splitting a multi-const `Const.rs` in the same pass

Parse the file into its leading `//!` block and one `(doc, def)` item per
`pub(crate) const` / `pub(crate) const fn`. Emit one file per item: the shared
`//!` block stays on the first (alphabetical) file, every other file takes a
one-line `//!` lifted from its own `///` doc, and the item is renamed to `Const`
(or `Fn` for a `const fn`). A `const fn` that reads a sibling const imports it
`use super::<Name>::Const as <Name>;`. In the same pass, emit the parent's
`pub mod <Name>;` declarations and rewrite every call site to
`...::<Name>::Const as <Name>` (value namespace, so the old spelling keeps
working) - the parent-only half is E0583, the site-only half is E0433.
