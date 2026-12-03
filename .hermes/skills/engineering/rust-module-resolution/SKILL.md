---
name: rust-module-resolution
description:
    "Use when materializing the reverse-relational Rust module graph: named
    module files, inline namespace indexes, child directories, visibility, cfg
    and macro resolution."
version: 1.0.0
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-module-resolution
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills:
            [
                rust-module-atomization,
                rust-semantic-migration,
                rust-source-schema-audit,
            ]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
    branches:
        - Development
owns:
    - Rust module graph mechanics and namespace materialization
    - Visibility, cfg, crate roots, imports, relative paths and compiler
      diagnostics
depends_on:
    - rust-source-taxonomy
    - aphrodite-orientation
supersedes: []
verification:
    source_of_truth:
        - .hermes/skills/engineering/rust-source-taxonomy/SKILL.md
        - crates/aphrodite/Source/Library.rs
        - crates/aphrodite-hermes/Source/Library.rs
mutation_level: mutate
---

# Rust Module Resolution for Atomic Source

Read rust-source-taxonomy first. This skill owns how the semantic key becomes a
legal Rust module graph; it does not decide the meaning of that key.

## When to Use

Load this when a Rust edit changes where a definition LIVES - a relocation, a
family collapse, a new named root beside a folder, an inline namespace index, a
kind-named leaf - and the question is whether the resulting module graph is
legal and whether every reference to it still resolves. Read
rust-source-taxonomy first: it decides the semantic key, this skill only
materialises it.

## Map

- `references/declaration-integrity.md` - the E0255/E0428/E0432 family: the
  three alias resolutions, duplicate declarations, missing child declarations
  and their verification gates.
- `references/reference-integrity-sweep.md` - the E0433/E0425 family: the
  context greps, the `--all-targets` gate that reaches `#[cfg(test)]` code, and
  per-segment triage of a moved root versus a moved middle segment.

The sections below are the always-on module-graph rules, in the order a
relocation meets them.

## Named modules and sibling folders

In a crate rooted at Source/Library.rs, a declaration pub mod Content; resolves
to Source/Content.rs or the legacy Source/Content/mod.rs, never both. Prefer
Content.rs only if Content owns a definition or a necessary declaration index.
Content.rs may declare pub mod Parse; which resolves to Content/Parse.rs.
Parse.rs may in turn declare Record and Git children. It does not need
Parse/mod.rs. A canonical Fn in Parse.rs is compatible with child declarations.

```rust
// Source/Library.rs (crate root)
pub mod Content {
    pub mod Parse;
}

// Source/Content/Parse.rs (atomic item + child declarations)
pub(crate) mod Record {
    pub(crate) mod Git;
}

/// Parse content using its selected format.
pub(crate) fn Fn() {
    // Existing implementation.
}

// Source/Content/Parse/Record/Git.rs
/// Parse one Git record.
pub(crate) fn Fn() {
    // Existing implementation.
}
```

Content and Record are inline namespace-only modules. The paths are
Content::Parse::Fn and Content::Parse::Record::Git::Fn. Rust resolves an
out-of-line module relative to its logical module directory, including inline
ancestors. Do not mistake physical directory names for a declaration. The
compiler still needs a mod declaration for every module. A declaration of a
child module is not a second independent domain definition.

A directory is not a module. A move that creates a new relation folder
(`Recognize/Function/Go.rs`, `Recognize/Class/JS.rs`) must materialize the
relation itself: `pub mod Function;` needs `Function.rs` or `Function/mod.rs`,
and a folder alone is E0583 for every file under it. When the relation owns no
definition of its own, inline it in the nearest owner:

```rust
pub mod Function {
    pub mod Go;
    pub mod JS;
}
```

and leave the leaves where they are. A wave that defers the build still catches
this: `Maintain/SourceSchema --audit declaration` reports the missing file
(E0583), which is why that audit runs before the handoff.

Use a pure inline namespace only when there is no canonical atomic item for it
and the node is small. A namespace-only node is inlined in its nearest owning
file whatever its child count or doc length: `Runtime.rs` holds
`pub mod Debug { ... }` with a dozen children and a long module doc, and
`Debug/` keeps the leaves. The named declaration-only file is a CONTEXT-ROOT
shape, never a mid-tree one: `Source/<Context>.rs` declared by `Library.rs` may
be a pure index (`Directive.rs`, `Hook.rs`), and that licenses nothing for
`<Context>/Family.rs` one level down. Read the context's own root for the
mid-tree answer - a landed `Source/Session.rs` inlines its namespace-only nodes
(`pub mod Registry { ... }`, `pub mod With { ... }`) - and give a named file
beside its folder only to a node that also owns a definition. A named
declaration-only `Node.rs` beside `Node/` is the exception, not the default - it
is for a node that ALSO owns a definition (`Content/Prepared.rs` holds the
`Struct`), or a documented review/tooling exception - and inlining a substantive
doc is not the harm it looks like: the doc moves with the block verbatim, and
the owning file is the one file a reviewer reads. A node with ONE child and no
definition of its own is usually better collapsed into the subject file
(`Outcome/Record/Fn.rs` -> `Outcome.rs`) than materialized at all. Do not
generate code or create thousands of lines in Library.rs simply to meet a count.
Keep the module order deterministic and preserve cfg annotations, docs and
visibility. Which doc survives a collapse depends on its shape: a namespace-only
facade keeps its doc verbatim on the inline block, re-addressing only the path
references it names; a facade whose module gains a canonical file moves its doc
onto that file, above the file's own module doc; and a unary kind directory
drops the facade's one-line summary, because the leaf already carries a superset
and keeping both leaves two paragraphs saying the same thing. A multi-child
facade whose flattened text is a PREFIX of its leaf's block
(`//! Re-applying a document to a live session.` above
`//! Re-applying a document to a live session - every section it has authority over.`)
is that same duplicate one level up: keep only the leaf block, or the
two-or-more-modules rule below emits the same sentence twice. The test is
`leaf.startswith(facade.rstrip("."))` on the whitespace-stripped `//!` text,
applied BEFORE the family rule - and run it BOTH ways. A one-line leaf doc that
the facade repeats as its own opening sentence (`facade.startswith(leaf)`, the
shape a handler file takes when its `//!` is just the tool's summary) is the
same duplicate, and the two-or-more-modules rule below will emit it a second
time without noticing. Keep the facade block alone there, and after every
facade+leaf join read the opening two paragraphs to confirm the sentence appears
once. There is a third shape the first two miss: the facade doc is the leaf's
one-line summary PLUS a rationale the leaf lacks (the two halves fail
differently, so they are split). Keep the facade doc alone and drop the leaf's
duplicate line - keeping both repeats the same sentence twice, and dropping the
facade loses the only statement of why the split exists. The choice is made by
SHAPE, not by length. A facade that declares two or more modules describes the
FAMILY, and its doc is kept above the leaf's own `//!` (joined with a `//!`
separator line) - deciding that pair by byte length silently drops a
module-policy paragraph whenever a function's doc happens to be longer. That
family rule assumes the two blocks say DIFFERENT things. When the facade block
is fully SUBSUMED by the leaf's - its opening sentence a paraphrase of the
leaf's opening
(`Non-destructive write of the embedded set into a resolved directory.` over
`Non-destructive write of the embedded directive set into one directory.`) and
its remaining paragraph restating the leaf's own Layout sentence - keep the leaf
block alone. The two-or-more-modules rule is about a facade that describes the
family in words the leaf does not use; applied to a paraphrase it ships two
paragraphs describing one module, which is the failure the prefix test above
exists to prevent. Compare the two flattened blocks before applying the family
rule, and name in the handoff which facade sentence you judged subsumed. Only a
unary kind facade is decided by length - after the stale-pointer shape is
excluded: a facade whose `//!` block is the leaf's own first sentence truncated
mid-word plus `The item lives in `Kind.rs`; this facade only declares it.` is
LONGER by line count and carries nothing, because the leaf completes the
sentence and the pointer is false once the kind file is gone. Drop that block by
SHAPE whatever its length; the length test applies only to a facade doc that is
a real summary. Emit exactly ONE block, the longer of facade and leaf, ties
keeping the facade - and print the dropped block beside the kept one, so a
paragraph that carried unique rationale is visible in the batch output instead
of silently gone. When the facade declares exactly one kind module and the leaf
IS the definition file, the collapse is a pure RENAME - `mv X/Kind.rs X.rs`,
delete `X/mod.rs`, `rmdir X` - with no doc assembly and no declaration to
re-home; assemble a merged file only when the facade also holds child
declarations or a unique paragraph. When one `//!` block describes a pair of
consts that must split into two files, the block stays on the first file and the
second takes a one-line module doc lifted from its own item doc; do not invent a
second paragraph and do not duplicate the shared one into both files.

Merging a facade's declaration index with its single leaf into one definition
file has one legal assembly order: every `//!` module doc first (the facade's
above the file's own), then the child `mod` declarations, then the imports, then
the item. A `//!` BLANK line separates the facade block from the leaf block

- joining them with a bare newline concatenates the last facade sentence and the
  first leaf sentence into one paragraph, which reads as a typo and silently
  rewrites both docs. Inner docs must stay above the first item or the merge is
  E0753, and declarations-before-imports-before-item is the shape the landed
  ARRT files use (`State.rs`, `Vars.rs`), so a reader meets the subtree before
  its body. Appending a declaration below an inner doc is safe; appending an
  inner doc below a declaration is not.

When the merge is scripted, anchor the declaration insertion on the LAST `//!`
line of the block, or on the blank line that follows it - never on the block's
first line. A `str.replace` keyed on the first doc line splits a multi-line
block and drops `pub mod Child;` between two `//!` paragraphs, which is E0753 at
the first item below it. Assert the anchor matches exactly once and print each
assembled file's byte length, so a half-split block shows up in the batch output
instead of at the next compile.

When the leaf's own `//!` is only a path-naming label
(`//! Template::Get::Fn: the currently registered [templates] section.`), keep
the facade's summary as the module doc and drop the label: re-addressing it to
the new path restates the module name the file already carries, and the contract
detail lives on the item's `///`. The landed tree shows one module doc per
file - read a migrated sibling before inventing a merge. Two `//!` paragraphs
that each describe the module are the failure, not the safe default.

Re-address named paths one at a time, never with a blanket substitution of the
old component. A trailing `/` in prose means a directory: drop it where the node
became a file (`Set/` -> `Set`, `Render/` -> `Render`), keep it where a child
directory still exists (`State/`, `Vars/`, `Extract/`, `Family/` while they own
children). A doc describing the file it now lives in names the item (`Fn`) or
the file, not a directory that no longer exists.

A rename invalidates the old ITEM name in prose too, not only the path: once
`Guarded` becomes `Fn`, `` `Guarded` adds its own `catch_unwind` `` and "inside
`Guarded`'s closure" survive every path sweep because they are bare identifiers
with no `::` in them. Grep the old item name after the path pass and re-address
each hit, past-tense narrative included - a name the tree no longer contains
cannot be resolved by the reader.

Do not add a path attribute to compensate for a broken plan. Existing
intentional path/include mechanisms must be inventoried separately, not silently
deleted.

When an earlier card already materialized the context root, EXTEND it in the
shape it already has and never convert one shape into the other. A root holding
inline blocks (`Source/Content.rs` with `pub mod X { ... }`) takes one more
block at the existing alphabetical position; a root holding named modules
(`Source/Context.rs` with `pub mod Directive;`) takes one more `pub mod X;`
line. Leave every other declaration byte-identical either way. Do not convert a
named-module root to inline blocks or the reverse, do not introduce
`Content/mod.rs`, and do not reorder another card's block while you are in the
file - the root is shared, and two cards rewriting it is the collision this
layout exists to avoid. The root repeats spellings: `pub mod Record {` appears
once inside `Parse` and once at top level, so anchor an insertion on the block's
own inner doc line and assert the anchor matches exactly once. A bare
`pub mod X {` anchor inserts the new block into whichever namespace the first
match lives in.

## Crate roots and visibility

The two Cargo packages have distinct Library.rs roots; the core Main.rs and
Hermes Bin/SetupHelper.rs are separate binary crates/roots. A module visible
through the library is not automatically visible through the binary's crate::.
Read Cargo.toml, explicit target paths and module declarations before moving
anything. The same filesystem path can be included by two targets; inspect each
target's graph. Do not move a core type into a proxy-only or scripting-only
module when the bridge consumes the core without default features.

`Source/Library.rs` is a Cargo target-path convention, not a rule the layout can
impose. A package whose `[lib]` table has no `path` key keeps `src/lib.rs` as
its crate root, and a relocation card that forbids a `Cargo.toml` edit cannot
rename it: the root IS `src/lib.rs`, holding the crate docs, the lint gates, the
`mod` declarations and the test battery, while the definitions move into
`src/<Context>.rs` beside `src/<Context>/`. Read the target's `Cargo.toml`
before planning a root move, and grep the same files you would in the big crates
(`src/lib.rs`, `src/main.rs`) to learn which root declares a subtree.

Moving items out of the root breaks its test battery's `use super::*`: the items
are no longer root children, so every unqualified call in a test body becomes
E0425. Add one `use crate::<Context>::...::Fn as <old_name>;` line per moved
item inside the test module and leave every test name and body byte-identical -
and keep the battery in the root rather than promoting it to `Test.rs`, because
a new module path renames every test's discovery identity.

A crate that gains its first kind-named leaves needs `#![allow(non_snake_case)]`
at the root - after the `//!` docs, before the first item - or the new `Fn`
functions warn on every build. Take the gate from the crate root you are
mirroring instead of silencing individual items.

A context that has no root file yet takes the shape its siblings already have.
When every landed context root is a named `Context.rs` beside its folder - even
a pure declaration index with no item of its own, such as `Content.rs` or
`Session.rs` - create the named file instead of inlining a long doc into
`Library.rs`; the crate root stays a flat index of `pub mod Context;` lines. A
`mv Context/mod.rs Context.rs` is byte-preserving and resolves identically, so
it is the zero-risk materialization for a 50-line facade doc with sixteen
children. Inline only when the owner already holds a block of that shape or the
node is small. When a card body says "inline into Library.rs", follow the landed
tree and record the deviation in the handoff instead of making one context the
only inline root in the crate.

Before moving a subtree, establish WHICH root declares it:
`grep -n "mod <Name>;" crates/<crate>/Source/Library.rs crates/<crate>/Source/Main.rs`.
A subtree declared by the binary root (`Main.rs: mod Guard;`, absent from
`Library.rs`) is binary-private; a target map that sends it into a library
context (`Transport/Guard/`) moves it across the crate boundary, and three edits
follow together: drop `mod <Name>;` from the binary root, re-root every binary
consumer to `aphrodite::<Context>::<Name>::...` (the binary's `crate::` never
reaches the library), and record that the subtree now inherits the library
module's feature gate (`#[cfg(feature = "proxy")] pub mod Transport;`). A
`use crate::{A::X, B::Y}` group whose members now split across the binary root
and the library crate root cannot stay one statement - split it into one `use`
per root. Never silently convert a binary-only module into public library API to
satisfy a diagram: say in the handoff that the map crossed the boundary and what
became reachable because of it.

Keep the narrowest legal visibility. Preserve pub for real cross-crate consumers
and published API, pub(crate) for crate consumers, pub(super) or private for
local use. A transposed operation may lose its previous ancestor privacy.
Resolve that by moving the owning item and its dependent impl together, or
deliberate narrow visibility with an explicit review; never blanket pub. Rust's
restricted visibilities must name ancestors, so a context transposition
invalidates every `pub(in crate::OldContext)` at once - the old path stops being
an ancestor of the moved item and the build fails on E0742. Rewrite them with
the imports, not after them: re-anchor to the narrowest new ancestor that still
contains every consumer (`pub(in crate::Content::Prepared)` when Apply, Claims,
Prepare and Segment all live under it), which is strictly narrower than the old
context-wide reach and therefore satisfies never-widen. Enumerate the consumers
from the code before choosing the ancestor; `pub(crate)` is a fallback, never
the default. Check private fields, impls, sealed traits and nested test access.

A `pub(super)` on a struct's FIELDS widens when the struct's own file collapses
onto its parent. `X/Struct.rs` declaring `pub(super) Field:` is visible in `X`;
merged into `X.rs` the same token is visible in `X`'s PARENT, which now also
holds every sibling module the collapse just created. Translate it to
`pub(in crate::...::X)` - `pub(in path)` accepts the item's own containing
module, so that is exactly the old reach - and leave `pub(super)` untouched in
the sibling impl files whose module path did not change (`X/Allocate.rs` is
still `X::Allocate`, so its `pub(super)` still means `X`).

Inlining a `#[cfg(test)] mod Test;` facade is a visibility decision too: the
block and every child stay private (`mod Test { mod Expand; }`), so a generator
helper that always emits `pub mod` widens the whole battery - emit `mod` for
that one block and `pub mod` for the domain namespaces.

## Imports and names

Rewrite the full logical path, not strings containing the old component. A
semantic map must identify the target crate/root, module path and item
namespace. When a brace group's ROOT changes rather than one member, rewrite the
members too: turning `use crate::{Resolve::X, Session::State::Struct}` into
`use crate::Session::{Resolve::X, State::Struct}` means every member loses its
own leading `Session::`; leaving it in produces `crate::Session::Session::...`,
which still parses as a path and so surfaces late and far from the edit. Use the
single-root form only when all members really do share the new root; otherwise
split into one `use` per root. A brace group whose ROOT is unchanged still hides
a moved prefix inside its members: moving `Prefetch` under `Runtime` leaves
`use crate::{Prefetch::Outcome::Enum, Session::State::Struct};` with no
`crate::Prefetch` substring to replace, so a
`text.replace("crate::Prefetch", "crate::Runtime::Prefetch")` pass misses it -
the members are the only place the old root appears. A bare `Prefetch::`
replacement then over-corrects the members already rewritten, and
`crate::Runtime::Runtime::Prefetch` still parses, so it surfaces late. A token
rename that reaches the crate ROOT collides with a declaration already there:
`s/ConfigurationLoader/Configuration/g` turns `pub mod ConfigurationLoader;`
into a second `pub mod Configuration;` beside the existing one, which is E0428
produced by the sweep itself rather than by the move. Re-read the crate root's
`pub mod` list after any sweep that renames a top-level component and merge the
two declarations into one line - the gate on that line is decided by the leaves,
not by whichever spelling happened to survive. Rewrite the member root with a
lookbehind that excludes both a segment separator and the new prefix
(`(?<![\w:])Prefetch::` -> `Runtime::Prefetch::`, applied AFTER the
`crate::Prefetch` pass), and cover the multi-line member form
(`use crate::{\n\tPrefetch::{...},\n\tSession::...,\n};`) where the member
begins a line and no `crate::` precedes it at all.

A kind-tail collapse is a SUBSTRING rewrite and misses a brace group's FIRST
member for the same reason:
`use crate::Guard::Cstr::{Fn::Fn as Cstr, Optional::Fn::Fn as Optional};` has no
`::` before the group's first `Fn`, so `text.replace("::Fn::Fn", "::Fn")`
collapses the second member and leaves `{Fn::Fn as Cstr}` standing. The stale
path still parses, and the resolver reports it as a plain
`FAIL <file> <old path>` on every file that imports through such a group - which
reads like a broken module rather than an unreplaced string. Sweep kind-tails
with a lookbehind (`re.sub(r'(?<![\w:])(Fn|Enum|Struct)::\1\b', r'\1', text)`)
and re-grep `(?<![\w:])(Fn|Enum|Struct)::\1` for zero hits before calling the
rename done.

Resolve self/super, nested use trees, glob imports, local aliases, associated
paths, type positions and macro paths. Keep a local import alias when needed to
distinguish two Fn/Struct imports; local use aliases are not public re-exports.
An alias may NOT equal a module declared in the same file (E0255): modules and
structs/enums/type aliases share the type namespace, so `pub mod Normalised;`
beside `use ...::Normalised::Struct as Normalised;` in one file is a duplicate
definition. This is the ordinary file-over-directory shape - the entry `X.rs`
declares its children and also consumes their types - so choose the alias before
writing it (`NormalisedLine`, `StateMachine`, `FileSummary`) and leave the body
identifiers alone by aliasing the constructor instead:
`let Normalised = NormalisedLine::new(Line);`. When the body spells the type as
a struct literal, keep the module name and qualify the literal instead of
aliasing: `Chain { Content:.., Touched:false }` becomes
`Chain::Struct { Content:.., Touched:false }` - one token per site, no new name,
and the body identifiers stay put. That is the common case when a merged
`Run.rs` declares `pub mod Chain;` while its own body builds the chain
accumulator. A plain type position takes the same treatment: `VecDeque<Entry>`
becomes `VecDeque<Entry::Struct>`, so a merged `Marker.rs` that declares
`pub mod Entry;` drops the `use self::Entry::Struct as Entry;` it inherited from
its leaf instead of inventing a second name for the same type. Prefer this over
a new alias whenever the file names the collided type only once or twice; reach
for a distinct alias (`NormalisedLine`, `StateMachine`) when the body names it
often enough that qualification would obscure the code. A function, static or
const alias is safe (`mod Decide;` plus `use ...::Decide::Fn as Decide;`, or
`pub mod Templates;` beside `use self::Templates::Static as Templates;`) because
those items live in the value namespace while the module occupies the type
namespace. E0255 is a TYPE-namespace rule; a module name may be reused by an
item that is not a type. In expression position the alias is also what a call
binds to (`Allowed.contains(..)` resolves to the const, not to the sibling
module), so the body identifier survives untouched. That safety ends the moment
the body spells a path THROUGH the alias:
`use Maximum::{Parameters::Const as Parameters}` beside a body of
`Parameters::Const` is E0433 "`Parameters` is declared as a constant, not a
type", because the FIRST segment of a multi-segment path is resolved in the type
namespace and a const is not a type. When the body walks `Module::Const`, import
the MODULE (`use crate::Content::Maximum::{Parameters, Signature};`) and let the
path carry the kind - never alias the const under the module's own name, and
never "fix" the site by rewriting `Parameters::Const` to a bare `Parameters`
when the item is a different value.

A collapsed const leaf is that same pair, emitted together: `X/Const.rs` holding
one named const becomes `X/<Name>.rs` holding `Const`, so the parent file gains
`pub mod <Name>;` and every body that used the old name imports
`...::<Name>::Const as <OldName>`. Emit both halves in the same edit; the
parent-only half is E0583, the site-only half is E0433. When the item's own name
IS the parent module's name (`Registration/Const.rs` holding
`static Registration`), `X/<Name>.rs` degenerates to `X/X.rs`: name the child
for the VALUE's subject instead (`Registration/Published.rs` holding `Static`),
and call sites read `Registration::Published::Static as Registration`. A static
or const alias may reuse the module's name because it lives in the value
namespace, so this choice costs no body edit. When the old body spelled the
const THROUGH its module (`Const::SAMPLES`, the shape an `X/Const.rs` leaf
forces on every caller), the alias goes on the ITEM instead:
`use ...::Sample::Const as SAMPLES;` and the body drops the `Const::` prefix -
the one edit no alias can avoid. Name the file for the value's subject in the
singular (`Sample`), keep the old plural identifier at the site, and do not
rename the body variable to match the file. The same rule catches a leaf that
gained children during a collapse - a merged `Nudge/Push.rs` must declare
`pub mod Maximum;`, a merged `Retrieval/Guidance.rs` must declare `Standard` and
`Verbose` - so before moving on, grep each new leaf's parent for
`pub mod <Name>;` for every child directory you created. **The declaration audit
cannot catch this one**: it validates declarations that exist, so a file nothing
declares is never compiled and the declaration audit still reports zero. A
hand-built merged file that gains `Middleware.rs` but not `pub mod Middleware;`
is caught by `--audit reachability`, which walks from the target roots: run it
at the CRATE ROOT - never the context directory - after a scripted merge pass. A
surviving `pub mod Child;` in the line multiset's `old - new` is the same
finding. The root matters for the same file-over-directory reason as the other
audits: a context root (`Runtime.rs`) sits BESIDE its directory, so a root given
as `Source/Runtime` cannot see it and reports every child of that root as
unreachable - 13 false findings for a subtree that had none, which reads as your
own breakage. Verify a borderline case with a standalone
`rustc --edition 2021 --crate-type lib --out-dir <scratch> probe.rs` instead of
guessing from memory. `-o /dev/null` alone is not enough on a sandboxed host:
`couldn't create a temp dir: Operation not permitted` comes from rustc's own
temp-dir creation, and exporting `TMPDIR` does not always satisfy it - passing
`--out-dir` at a writable scratch path does. Read the warnings, not just the
error count: a correct probe emits only the house-style `non_snake_case` /
`non_upper_case_globals` lints, and an `unused import` line reported beside an
unrelated unresolved symbol is not a verdict on the alias you are testing - fix
the unrelated error and re-run before concluding anything. No `pub use` at all -
not a facade alias, not a forwarding wrapper, and not a
`pub(crate)`/`pub(super)` shim beside a test-support module; the restricted
forms are the same statement with a narrower audience. A consumer is repointed
at the leaf path in the same wave. Never introduce one merely to conceal a
duplicate key. An external compatibility contract is a separate reviewed
exception, not permission to change public paths silently. A `use X::{self, Y};`
group is legal Rust and imports `X` plus `X::Y`. If a resolver you cite reads
the `self` member as the segment `crate::X::self` and reports a failure, that is
a resolver blind spot, not a broken path - confirm by reading the line - and the
cheap way past it is to write the group as `X, X::Y` (two members, same root).

Example: use crate::Content::Parse::Record::Git::Fn as ParseRecord; is a local
binding. A sibling crate uses aphrodite::Content::Parse::Record::Git::Fn if the
item is public. Associated method files contain impl blocks; call through the
owner type, not through a fictitious module::Fn export. Preserve trait method
names and one coherent trait impl. A macro_rules definition can have different
visibility and macro_export behavior; inspect its namespace before choosing
Macro. See rust-module-atomization/references/kind-named-leaf-compile.md.

Relative imports move only when the logical depth does. A file collapsing from
`X/Fn.rs` to `X.rs` loses one level, so a former sibling module that is now its
child is reached as `self::Sibling`: `use super::Line::Fn::Fn as Line;` becomes
`use self::Line::Fn as Line;`.

The same arithmetic governs every `use super::` in the moved body, and the
NESTED unary collapse is the case that slips: `X/Y/Fn.rs` -> `X/Y.rs` removes
the `Fn` module level, so `use super::super::Struct::Struct` (the struct lives
in `X`) becomes `use super::Struct` - one `super` fewer, not the same count with
the kind tail dropped. Keeping the old level still names a real module in most
trees, so the import compiles and the failure surfaces at the item, far from the
edit. After a batch collapse, list every `use super::` / `use self::` in the new
files beside its derived module path and re-derive each target from the NEW path
(`relpath.with_suffix("").parts()`, kind-named segment included). Only the files
whose own kind segment vanished lose a level; a file whose path is unchanged
(`X/Y/Child.rs` where `Y` merely became an inline block) keeps its `super` count
byte-identical, and that is the majority of them.

That re-anchor is for an ITEM reached THROUGH a sibling module. An import of the
MODULE ITSELF must be DELETED, not re-anchored: after the collapse the file
declares `pub mod Sibling;`, so `use self::Sibling;` in that same file is E0255
(the import-vs-item form; two `use` imports of one name is E0252) - the name is
defined twice - and so is the crate-rooted form
`use crate::Setup::Execute::{Apply, Failure};` inside the file that became
`Execute.rs`. Three shapes, one rule:

- `use super::{Await, Capture, Outcome};` -> delete the statement; the children
  are in scope by declaration.
- `use super::{super::Download, Install, Locate};` -> split it: keep
  `use super::Download;` for the name that is still a SIBLING of the new file,
  drop the members that became children.
- `use crate::X::{Moved::{A, B}, Stayed};` -> keep `Stayed`, drop the
  `Moved::{..}` member.

The tell is mechanical: list the file's new `pub mod` names and grep its `use`
lines for those names. A name on both sides is a statement to delete; a name
imported from a path that is no longer an ancestor is the `super` -> `self`
re-anchor. Applied as a blanket `super::` -> `self::` substitution, the module
import becomes a duplicate definition that no anchor assertion catches.

Count `super` from the MODULE PATH, not from the directory: `X/Y/Fn.rs` is the
module `X::Y::Fn` (the kind-named file is itself a module), so `super::super`
inside it is `X`, not the parent of `Y`. Reading `super` off the directory makes
a correct import look one level too deep and invites "fixing" it into `super::`,
which then resolves to `X::Y` and fails at the call. Derive the level from
`path.with_suffix("").parts()` (every component, `Fn` included) and subtract
only the levels the collapse actually removed. Replacing a `mod.rs` facade with
an inline block moves nothing logically, so `super::Sibling` inside its children
still resolves and must be left byte-identical - rewriting it to `crate::` is
churn that buries the real break in the diff.

## Physical path and feature hazards

- Move include_str!, include_bytes!, include!, file! snapshots, cbindgen
  configuration, Cargo target paths, scripts, packaging and workflow filters
  according to their actual resolution rule. Compute relative paths from the new
  source file, not by guessing a number of parent segments.
- For a blob under a fixed crate-relative path, prefer
  `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/..."))`. That
  address is depth-independent, so a later move of the source file cannot break
  it; a `../` count always re-encodes the depth the move just changed. Before
  repairing an include path, prove the blobs are intact against the policy
  baseline (`git diff --stat <baseline> -- <assets dir>` empty): an empty diff
  is a path bug, a non-empty one is content loss and needs a different repair.
- Format the touched file through the repo's pinned toolchain; the
  stable-vs-nightly divergence and single-file scoping belong to
  `repo-formatting-gates`, not here.
- Preserve all outer and inner attributes, cfg, cfg_attr, lint gates, module
  docs, macro ordering and test declarations. When an inline block replaces a
  module file, place its attributes and inner docs at the correct boundary: the
  dissolved file's `//!` lines go INSIDE the block body, above its first
  declaration. Above the `pub mod X {` item the same lines are E0753, and above
  the item you would need `///`, which is a different doc kind.
- A feature-disabled file may be structurally valid but never compiled. Check
  default, no-default, all-features and each meaningful supported combination.
  Check the bridge's no-default dependency in a separate invocation, because
  workspace feature unification can hide a missing dependency.
- When a gated context root becomes ungated, three mechanical edits follow
  together and only the third is visible in a default build. (1) The gate moves
  from the parent `mod` line onto the narrowest leaf `mod` lines - one
  `#[cfg(feature = "...")]` per leaf that touches the optional dependency, never
  a gate on a shared parent. (2) Every `#[cfg(test)] mod Test;` inside the
  now-ungated root must become `#[cfg(all(test, feature = "..."))]`: the parent
  used to supply that half of the condition implicitly, and the no-default test
  build now compiles the battery against absent types. (3) A `use` of a gated
  type inside the ungated tree keeps its own `#[cfg]` on the import as well as
  on the item that consumes it - an ungated `use` of a gated type is E0432 in
  the no-default leg and nowhere else. Verify with the CONSUMER's command
  (`cargo check -p <crate> --no-default-features`), never the workspace check.
- Keep case-insensitive filesystem collisions out of the plan. Use a temporary
  path for a case-only rename on a case-insensitive checkout.
- Preserve path privacy and lifetimes; reorganizing a module can change drop,
  macro scope, and resolution even when code bodies are copied verbatim.

## Diagnostic triage

| Symptom     | Likely fault                                                                                                                               | Correct response                                                                                                                                                    |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| E0583       | Missing declared module file                                                                                                               | Resolve relative to the owning logical module                                                                                                                       |
| E0761       | Both Foo.rs and Foo/mod.rs                                                                                                                 | Choose one canonical owner                                                                                                                                          |
| E0428       | Duplicate `pub mod X;` in one file, or duplicate item                                                                                      | Delete the later declaration; compare semantic keys for items                                                                                                       |
| E0255       | `use`/alias name equals a `pub mod` name in the same file (type namespace)                                                                 | Delete a redundant module import, qualify a nested-kind alias (`X::Enum`), or keep a const/static/fn alias (value namespace) - never `as Other*` or a module rename |
| E0432/E0433 | Stale import, wrong root or cfg, a missing `pub mod X;` for an existing child file, or a MIDDLE segment that moved while the root survives | Resolve symbol in the correct target graph; add the declaration if the file exists                                                                                  |
| E0603/E0616 | Module or field privacy changed                                                                                                            | Inspect previous visibility and actual consumer                                                                                                                     |
| E0573       | Imported module instead of type                                                                                                            | Use canonical module::Struct or ::Enum                                                                                                                              |
| E0119       | Trait impl split into multiple impls                                                                                                       | Restore complete trait impl                                                                                                                                         |
| E0753       | Inner doc in wrong context                                                                                                                 | Move docs to the owning module boundary                                                                                                                             |

The full post-relocation repair order for the E0255/E0428/E0432 family - the
three resolutions, duplicate declarations, missing child declarations and the
verification gates - is in `references/declaration-integrity.md`.

The E0433/E0425 reference sweep - the four context greps, the `--all-targets`
gate that reaches `#[cfg(test)]` code, and the per-segment triage that tells a
moved middle segment from a moved root - is in
`references/reference-integrity-sweep.md`.

## Verification

Run the structural audit first, then the actual Cargo matrix from
rust-semantic-migration. Never treat a balanced-braces check or regex match as a
module resolver. Compiler results are the authority, and tests must still be
discovered. No claim of compilation is valid without an actual exit status from
the correct checkout and target.

| Claim                              | Evidence source                                           | Test                               | Pass condition                        | Failure response                                         |
| ---------------------------------- | --------------------------------------------------------- | ---------------------------------- | ------------------------------------- | -------------------------------------------------------- |
| Inline namespace resolves          | Rust module declarations                                  | cargo check for owning target      | No resolution errors                  | Repair logical owner                                     |
| References resolve in test targets | `#[cfg(test)]` modules, `tests/`, `examples/`, `benches/` | `cargo check --all-targets`        | Zero E0433/E0425 in that run          | Repair the stale `use`; a lib-only check is not evidence |
| Visibility preserved               | Both packages and binaries                                | Check consumer targets             | No privacy regression                 | Review narrow visibility                                 |
| Feature isolation                  | Cargo manifests                                           | Separate no-default/feature checks | All supported graphs compile          | Repair gates or report blocker                           |
| File references preserved          | include macros and packaging                              | Packaging and FFI gates            | Embedded assets and symbols unchanged | Restore path/contract                                    |

A card whose definition of done is a `grep -c <token>` count is defeated by
prose that names the token: a doc comment mentioning `CARGO_MANIFEST_DIR` makes
the count read 8 for 7 includes. Keep the counted token out of comments, or
count a pattern only the code can carry
(`grep -c 'env!("CARGO_MANIFEST_DIR")'`) - and read a `grep -c` result as a
count, not a verdict, when the surrounding text can match the same pattern. When
the gate is instead `grep -rn <retired-token> crates/ --include=*.rs` printing
NOTHING, and the deliverable is a migration table that must name that token, the
tables cannot live in the `.rs` comment that documents them: put them in
`.hermes/notes/<TOPIC>.md` and leave a pointer comment in the source that still
states the rule in prose. The note sits outside `crates/`, so the gate stays
empty and the record survives; an inline first draft produces exactly the hits
the gate forbids, all of them in the comment.
