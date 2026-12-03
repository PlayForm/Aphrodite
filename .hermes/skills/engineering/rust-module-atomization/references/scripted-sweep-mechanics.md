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
- Reconcile the plan against the tree before the first write: a relocation of N
  leaves out of a subtree of N+M files must name all N+M inputs, facades
  included. A teardown that removes only the leaves and then asserts "no
  leftover files" stops MID-teardown - every new file written, every leaf gone,
  the facades still standing - which is the one state that reads as success in
  a directory listing and is not.  Delete the facades in the same pass, and make
  that leftover check a pre-write inventory assertion, not a post-write one.
  Build the input set from the PLAN - every legacy path - not from the files the
  pass happened to read: a unary facade whose one-line summary you deliberately
  discard is neither read nor renamed, so a `consumed` set collected from reads
  leaves it unclassified and the assert fires once per forgotten facade, each
  iteration costing a full restore-and-rerun. Keep an explicit `dropped` set
  beside `consumed`, and report the WHOLE unclassified set in one message
  instead of stopping at the first hit.
- A teardown that walks the scope directories and deletes every file deletes
  your own output. The pass writes the merged targets first, and they sit under
  the same directories the legacy leaves came from (`Terminal/Entry.rs` beside
  `Terminal/Entry/Fn.rs`), so `for f in walk(scope): remove(f)` erases them
  together with the legacy files - only the top-level `Node.rs` files escape,
  and the tree reads as a half-applied move. Build the target set from the move
  table and skip it explicitly (`if rel in targets: continue`), or delete the
  legacy files BEFORE writing any target. Snapshot the legacy inventory first
  and assert `removed == len(legacy)` so an over-match stops the pass instead
  of shrinking the tree silently. The DIRECTORY form of the same over-match is
  `shutil.rmtree(X)` where `X/` is both the legacy facade's directory and the
  parent of a target you just wrote (`Directive/Test/Expected.rs` under the
  `Directive/Test/` that is about to be removed): the file-level skip list does
  not apply because the delete names a directory, and 17 written targets vanish
  while the batch still prints one WROTE line each. Delete every legacy
  directory FIRST and write into the emptied tree, or write the children only
  after the `rmtree` calls. Recover by re-running ONLY the target-assembly
  stage from the pre-move dump - `git` cannot restore a file it never tracked,
  and the dump is the only copy of the legacy bytes that still exists.
- A "carry the unchanged files forward" step is the same over-match from the
  other side. Seeding every original path that is not consumed by a rename or an
  assembly re-creates each unary `mod.rs` facade at its own address, because a
  facade is neither renamed nor assembled - it is DELETED. Exclude every
  `mod.rs` under the scope from the carry set, not only the four an assembly
  consumes: the pass then reports success with the facades restored, the file
  count above the plan, and `find <scope> -name mod.rs` non-zero. Assert the
  post-pass file count against the move table (`leaves + roots kept`) before
  trusting the batch output, and if the facades did land, delete them and re-run
  the empty-directory prune - do not re-run the whole pass, whose originals are
  already gone.
- Prune the emptied tree bottom-up and never sort the walk. `sorted(os.walk(d,
  topdown=False))` restores parent-before-child, so the first `rmdir` of a
  parent hits a non-empty directory, raises, and aborts the teardown with files
  already created and only part of the legacy tree removed. Iterate the walk
  exactly as `topdown=False` yields it.
- Print one line per file with its anchor, and each assembled file's byte length,
  so a truncated assembly is visible in the batch output.
- A `patch` or `write_file` call that errors while decoding its own response may
  still have applied the edit. Re-read the target before re-applying, or the
  retry inserts the replacement twice - a duplicate `use` line is E0252. The
  same failure ABORTS a bulk emit loop on its first iteration: the first file is
  on disk, the rest are missing, and the traceback names the wrapper rather than
  the tree, so the batch looks untouched. Enumerate the scope after the failure
  and write only the files that are absent; for a batch of many small files
  prefer a plain `open(path, "w")` write over the tool wrapper - the write is
  the operation, and its response is not evidence about it.

## The context root goes one level up

A `put(rel)` helper that joins the subtree path writes the family root to
`Source/<Context>/<Context>.rs`. The root sits BESIDE its folder
(`Source/Debug.rs` beside `Source/Debug/`), so special-case it against the crate
`Source` path and assert the output set holds no `<Context>/<Context>.rs`.

The resolver signature of that one misplaced file is three symptoms at once:
`E0583 Library.rs mod <Context>; -> missing <Context>.rs`, a second `E0583`
naming `<Context>/<Context>.rs` as though the root were a module of itself, and
an orphan report listing every child of the family. Each reads like a broken
module graph and none of them is, so verify the root's own path before repairing
a single declaration.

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

## Expand the `use` tree to leaves; do not chase string rules

A string-rule sweep (`Proxy::X` -> `Transport::X`, `::Fn::Fn` -> `::Fn`) works
until a statement is a brace group whose members now resolve through two crate
roots. Then no single replacement string is correct: the group has to split.
Rewrite the statement as a tree, not as a string.

1. Parse `use ... ;` with a brace-depth counter (never `[^}]*`).
2. Expand to `(full_path, alias)` leaves: split the group body on commas at
   depth 0, then recurse into any member that still contains `{`.
3. Map each leaf by EXACT dict lookup and assert every leaf you own is a key in
   it. A prefix rule silently retargets a leaf that merely starts with the same
   segments; a missing key is a definition the plan forgot, and it must stop the
   pass before any write.
4. Regroup the mapped leaves and re-emit. Group by the first three segments
   (`crate::Transport::Request`) and take the longest common module prefix
   within each group, so `Cache::Lookup::{Enum::Enum as CacheLookup, Fn::Fn as
   LookupCache}` comes back as one group while `crate::Proxy::Metadata::...`
   returns to its own statement.

5. Post-condition: grep the OLD ROOT SEGMENT, not the old leaf path, and read
   the exit status. A group that factors its shared prefix out of the members
   (`use crate::Proxy::Cache::{Entry::Struct::Struct as CacheEntry, ...}`) has no
   member whose text equals `Proxy::Cache::Entry::Struct::Struct`, so every
   leaf-level string rule misses it while the root segment survives in the file.
   `grep -rn 'Proxy::(State|Storage|Cache|Metadata|Measurement)\b'` must exit 1;
   a hit in a file you just assembled is this shape, not a stale import, and is
   repaired by rewriting the whole group. Run it over the tree before any claim
   of a clean sweep - the module resolvers report a surviving path only when it
   resolves through an inline module (`INLINE`), never as `FAIL`.

Splitting the alias is where naive implementations break. `str.partition(' as ')`
on a member finds the FIRST occurrence, which inside
`Request::{Context::Struct::Struct as RequestContext, Route::Enum::Enum as
RequestRoute}` is nested - the target becomes a truncated path and the member is
emitted as garbage that still parses as a path, so it surfaces late. Split
commas at depth 0 first, then strip a trailing ` as Alias` only when that
separator sits at depth 0 of the member.

A merged file's own child declarations create the E0255 it inherits. Collapsing
`FirstLine/Fn.rs` into `FirstLine.rs` gives the file a `pub mod Rule;` the leaf
never had, while the leaf still carries `use ...::Rule::Type::Type as Rule;` -
a type alias and a module share the type namespace. Delete the import and
qualify the type at its one or two sites (`const Rules:[Rule::Type; 3]`); do not
rename the alias, which leaves the import and the body disagreeing. Every merged
file that gains children needs this read: list its new `pub mod` names, then
check each `use ... as <Name>` in the same file against them.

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

## A renamed item is a second rewrite shape, not the kind-pair collapse

`X::Kind::Kind` -> `X::Kind` collapses a kind DIRECTORY. A leaf that held a
named item (`Struct.rs` with `struct Accumulator`) collapses differently: the
module loses its kind segment AND the item is renamed to the kind, so the
call-site path is `X::Struct` with the trailing old item name gone
(`X::Struct::Accumulator` -> `X::Struct`). A `::Kind::Kind` regex misses it, and
a blanket "drop the last segment" rule corrupts every path that ends in a real
item name. Enumerate both shapes from the move table before sweeping -
`(path, kind, kind)` for a kind directory, `(path, kind, old_item)` for a renamed
item - and apply the longer suffixes first.

The renamed-item case needs an IMPOSED alias, not just a shorter path: the body
still spells `Accumulator::NewWithin(..)`, so the `use` that binds the type must
emit `...::Output::Struct as Accumulator`. Model rules as
`(old suffix, new suffix, alias to impose)` over the segment tuple and set the
alias when the rule fires; embedding ` as Accumulator` in a replacement STRING
instead breaks the next pass, because the regrouped path then contains a
fragment that is not a path segment.

## One alias rule, one file that must not take it

An imposed alias is global to the family, and the merged file that declares a
child of that name is the exception: `Registry/Capacity/Struct.rs` renamed to
`struct Struct` wants `Registry::Capacity::Struct as Capacity` at its consumers,
but `Registry.rs` itself declares `pub mod Capacity;`, so the same import there
is E0255. Keep a per-file suppress list keyed by the REWRITTEN suffix
(`Runtime::Poll::Registry::Capacity::Struct`) and drop the entry BEFORE
regrouping - editing the import afterwards means re-parsing a rendered group -
then qualify the one type position that used the alias (`Bound:Capacity::Struct`).
A suppressed member with no type position to qualify is a member you never
needed to import.

## Doc blocks when two files become one

`facade_doc + "\n" + leaf_doc` glues the facade's last `//!` line directly onto
the leaf's first, so two paragraphs describing the module read as one run-on.
Join with a `//!` separator line:

```
//! ...facade doc...
//!
//! ...leaf doc...
```

Join doc BLOCKS, never doc lines. The obvious implementation - flatten each
`split_doc` result into a list of `//!` lines, extend one shared list, then
`"\n//!\n".join(lines)` - inserts a separator between EVERY line, producing a
double-spaced doc block that is still legal Rust, still writes cleanly, and
still prints the byte count you expected. Keep each source's block as ONE
joined string and join the blocks. No anchor, count or compile gate sees the
difference, so read the first twenty lines of a single assembled merge before
the batch runs rather than after.

Which facade doc survives follows rust-module-resolution: a unary kind facade
drops its one-line summary (the leaf's `///` is a superset); a substantive
facade doc is kept above the leaf's own `//!`; a facade whose flattened text is
a PREFIX of the leaf's block is dropped entirely rather than duplicated.

Take the facade's `//!` BLOCK, never the facade file whole. `mod.rs` is doc plus
a declaration index, so `read(X/mod.rs)` used as "the facade doc" carries every
`pub mod Child;` line into the assembled file and then the rendered declaration
list emits each of them a second time - E0428 on a file that reads as a clean
merge in the batch output, because the WROTE line and the byte count are both
what you expected. Always run the same `split_doc` helper over the facade that
you run over the leaf, and assert the facade variable starts with `//!` before
joining it. The
prefix case includes the near-verbatim one the first-line heuristic misses - a
facade one-liner ending in `.` where the leaf continues with ` - ...`
(`//! Re-applying a document to a live session.` above `//! Re-applying a
document to a live session - every section it has authority over.`) - so test
`leaf.startswith(facade.rstrip("."))` on the whitespace-stripped `//!` text,
not string equality on the first line. In a tree
whose facades are one-line summaries that the leaves already carry, the common
answer is DROP - decide it by comparing the two flattened blocks, not by
defaulting to "keep both", or every merged file ends up with two paragraphs
saying the same thing.

A file that also gains child declarations puts a blank line between the doc
block and the first `pub mod`, and another between the last declaration and the
first `use`:

```rust
//! ...doc...
//!
//! ...doc...

pub mod Decide;
pub mod Send;

use ...;
```

Emit those blank lines in the assembler. `//!` immediately followed by `pub mod`
is legal Rust, so no compile gate catches the missing line and the batch
disagrees with every landed sibling only on review - read one already-migrated
file of this shape before writing the join.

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

A leftover `X/mod.rs` beside the new `X.rs` is invisible to BOTH resolvers.
`check-mod-declarations.py` reports `missing=0`, because nothing declares `X`
twice and it has no collision to report; `check-orphan-modules.py` files the
leftover under its legacy-facade count instead of calling it an orphan. Only the
compiler sees it, as E0761, and a deferred-build wave has no compiler. So the
pass is not finished when the writes and deletes succeed: close it with
`find <scope> -name mod.rs` and require exactly the context roots you
deliberately kept (the crate-level `Node.rs` equivalents), reading the file list
rather than a count of zero - a scan rooted at the family instead of the scope
reports a clean zero while the sibling facade sits one level up.

## The doc extractor stops at the first item

A `split_doc`-style helper that returns the leading `//!` block returns ONLY the
module doc: every `///` item doc lives in the body. An anchor written against a
`///` line therefore matches 0 times when applied to the doc variable - the
assert fires, which is the good outcome, but the temptation is to drop the
anchor instead of moving it to the body. Split the header into `//!` lines and
`rest`, apply `//!` anchors to the first and `///` anchors to the second, and
never widen an anchor to a substring that happens to appear in both.

Anchor the OTHER variable too. A count asserted over the body misses an
occurrence the same rewrite must fix inside the `//!` block: a module doc that
spells a path as prose ("the resolution itself is `Resolve::Fn::Fn`") carries
the very segment the call site below it is collapsing, so the pass reports
`found 1, expected 2` on a file whose two occurrences are one doc and one call.
Run the rewrite over both variables and assert each count, or over the whole
text before splitting it - a doc left holding the old path is the one stale
reference no compiler ever reads.

## Declarations come from the facade, not from memory

Build the merged file's child `mod` list by reading the facade's own `mod` lines,
not by retyping the names. A retyped list drops the annotations attached to
them: `#[cfg(test)] pub mod Guard;` becomes `pub mod Guard;` and the gate is gone
with no anchor to fail on. When the list must be reordered (alphabetical in the
landing tree), sort the lines you read rather than the names you remember, and
carry each line's preceding attribute with it.

Subtract the child whose file you just merged in. The facade's list is the
subtree's shape BEFORE the merge, so `Task/Status/Stored/mod.rs` still says
`pub mod Struct;` after `Struct.rs` became the body of `Stored.rs`; emitting it
declares a file that does not exist, and the declaration resolver is the only
gate that reports it (`missing=1` on a line you skim past in a 1,400-line
check). Read the facade's list, then delete the entry naming the leaf you
merged.

Do that subtraction INSIDE the helper that renders the declaration list - skip
any facade line whose module name equals the merged leaf's basename - not in a
per-row override table. A table subtracts only the rows you remembered to fill
in, so the childless facades (the majority of a collapse wave) each carry a
`pub mod Fn;` into the file that just became `Fn.rs`, and the declaration
resolver reports one `missing=` line per collapse: a batch of 35 E0583s that
reads like a broken plan instead of one skipped filter.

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

Enumerate the rewrite set by grepping the OLD fragments over the subtree, not
by listing the `use` statements. A fully-qualified call expression carries the
same collapsed tail and appears nowhere in a `use`:
`crate::Hook::Passthrough::Fn::Fn(Reason.Text())` survives every import-oriented
rule and fails at the call as E0433. After the pass, grep the subtree for the
bare kind pair, classify each hit by owner, and repair every hit in your own
families - a hit in an unmigrated neighbour belongs to that card.

## A failed anchor aborts before any write - and never via `SystemExit`

Stage every rewrite in memory, assert every anchor, and write only after the
whole batch has passed. When the pass runs inside `execute_code`, a
`raise SystemExit` (or `sys.exit`) kills the kernel: the call returns empty
output, the files already written stay on disk, and the tree is left neither old
nor new. Raise a normal `Exception`, catch it per file, collect the messages,
print them, and stop; the kernel survives and the half-applied batch is visible
instead of silent.

## A doc anchor is ONE line, never a sentence

A `//!` sentence wraps at the comment margin, so an anchor written as the full
sentence (`"because `Schema/Test/` is this module's own unit-test tree"`) matches
0 times while the same words are visibly in the file - the break sits between
`own` and `//! unit-test tree`. Anchor the single line the replacement actually
changes (`"`Schema/Test/`"` -> `"`Tool/Schema/Test/`"`) and assert its count.
When the anchor does fail, the pass must still leave the tree in ONE state: do
the relocations and the reference rewrites as separate stages (relocate, assert
zero leftovers; then rewrite, stage-and-assert before writing), or a mid-pass
assert stops with every file already moved and no import repaired. A resume
script that starts at the failed step must assert the earlier steps landed
rather than replaying them - `shutil.move` on a missing source raises, and
re-running the move half is not idempotent. Label every assertion
(`rep(t, old, new, count=2, label='Port call')`) so the failure names the step,
then read the tree and cut a CONTINUATION from that section: the sections above
it already wrote their targets and deleted their legacy files, so re-running
the head of the script raises on the first `read()` of a file it removed.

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

## Splitting a multi-item `Fn.rs` in the same pass

A leaf whose module doc names four target addresses is a four-way split, and the
same pass can do it. Slice the file on the first line of each item's `///` doc
(the doc line is unique per item; a bare `///` anchor matches every one), then
emit one file per item:

- rename the item to `Fn`, keep its `///` doc verbatim above it;
- give the file a one-line `//!` lifted from that doc's first sentence - the
  module's umbrella `//!` belongs to the parent root now, and a paragraph in it
  that described the split as blocked is false once the split lands, so drop it
  rather than re-addressing it;
- give each file only the `std` imports its own body needs. `use std::{ffi::{CStr,
  CString}, os::raw::c_char};` becomes two separate statements across the
  outputs, which the code multiset reports as `ffi::{CStr, CString}` gone and
  `ffi::CStr` / `ffi::CString` added - an expected rewrite, not a lost line;
- an item that calls a sibling emits `use super::<Sibling>::Fn as <old_name>;`,
  so its body keeps the old identifier and the call sites that spell
  `Guard::Panic::Fn` read exactly like the ones that spell `guarded` through the
  alias.

## Scope every tree-wide grep

`grep -rn <pattern> crates/` can exceed a two-minute timeout on this tree, and a
timed-out grep returns exit 124 with no output - which reads exactly like a
clean sweep. Scope the search to the source roots (`crates/*/Source`,
`crates/*/tests`) or use the ripgrep-backed search tool, which skips build and
dependency trees. The same rule applies to the post-pass verification grep: a
gate that cannot finish is not a gate that passed.
