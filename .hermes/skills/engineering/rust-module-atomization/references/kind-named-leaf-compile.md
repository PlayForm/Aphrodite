# Kind-named atomic exports: the compile-time rules

The new canonical physical layout is defined by rust-source-taxonomy. Kind
identifiers live inside semantic files. Legacy Fn.rs, Struct.rs and mod.rs
examples below are migration inputs, not recommended paths.

Answers: why `crate::Domain::Fn::Fn` does not resolve, why splitting a trait
impl fails, why a PascalCase local breaks its own type, and why a green default
`cargo check` misses a broken module.

## An inherent-method leaf is called, not imported

A semantic file `Domain/Operation.rs` holding `impl Struct { pub fn Fn(...) }`
defines no item named `Fn` in the module `Domain::Operation`.
`use crate::Domain::Operation::Fn;` is
`E0432: unresolved imports ... no Fn in Domain::Fn`, and the fix is not another
path: call the method - `Struct::Fn(...)` for an associated fn, `value.Fn(...)`
for a method. `Domain::Operation::Fn` is the path for a FREE function in that
file. Decide which you are writing before you write the leaf; converting between
the two later touches every call site and every verification file.

## One trait impl is one item

`impl Trait for T` may appear once per crate. Three leaves each holding one
method of the same block are
`E0119: conflicting implementations of trait ... for type ...`. Put the whole
block in one file - a semantic trait/owner path such as `Default/Domain.rs`,
with the complete trait impl - and keep the per-method docs inside it. Splitting
an INHERENT impl across files is legal; splitting a trait impl is not.

## A PascalCase local shadows its own type

House style names bindings for the domain, so
`let mut Mailbox = Mailbox::default();` is the natural line - and it fails. The
local shadows the imported type in the value namespace, so `Mailbox::default()`
after the binding resolves against the binding:
`E0425: cannot find function 'default' in module 'Mailbox'`. Name the instance
for its role (`Store`, `Table`, `Session`) or qualify the constructor. The same
trap fires on `T::new`, `T::from` and every associated call written after the
shadowing binding - so name the instance differently, do not just reorder the
lines.

## A closure parameter cannot reuse a tuple struct's name

`|Color| Color.0 <= 0xFFFFFF` where `Color` is a newtype is
`E0530: function parameters cannot shadow tuple structs`. Rename the parameter
(`|Swatch| Swatch.0`). A `let` binding that reuses the tuple struct's name fails
the same way.

## Feature-gated modules are invisible to the default check

`#[cfg(feature = "x")] pub mod Native;` is not compiled by `cargo check` without
the feature, so a missing or ambiguous module declaration inside it, a stale
path or a broken signature stays latent while every gate you ran is green. Two
gates close it: run the structural mod-resolution script over the WHOLE tree (it
reads files, not the build), and compile each feature once -
`cargo check -p <crate> --features <f> --all-targets` and
`cargo test -p <crate> --features <f>`. When a feature's dependency does not
build (a broken pinned upstream), verify it structurally and say so; never imply
a build you could not run. Make the workspace gate honest instead of blanket:
`cargo check --workspace --all-targets --exclude <blocked> --exclude <its dependent>`
exits 0, which reports the real result - everything else builds - and names
exactly what the pin blocks. Never patch a pinned upstream checkout to turn your
own gate green; that trades a truthful red for an untracked fork.

## Read the attribute macro before renaming what it names

An attribute can pin a parameter name or a function's spelling, and a rename
pass cannot see the requirement. Read the macro's own source first (the
attribute's actual semantic source file or the proc-macro crate) and keep what
it asserts:

- an attribute that requires its first parameter to be named `sink` rejects
  every other spelling with `requires sync function with explicit sink first`;
  it also rejects an `async fn`, so the wrapper stays synchronous;
- an SDK that derives a registered name from the identifier fixes that one
  function as `snake_case` forever (`#[tool] async fn verify_fixture`), because
  the caller looks the tool up by that spelling;
- a diagnostics-style derive that forwards only unconditional unit variants
  rejects a `///` on a variant
  (`diagnostics currently supports non-generic unconditional unit variants`) -
  move the meaning into the enum's own doc.

Record each carve-out in the style document with the owner that fixes it
(`snake_case` because the SDK derives the name), or the next pass "repairs" it
back.

## An `include!`d verification file takes `//`, not `//!`

A file pulled in by `verify!("verification/x.rs")` is textually included inside
a module that already has items, so an inner doc comment is
`E0753: inner doc comment doesn't annotate this use import`. Open such a file
with `//` line comments. Its imports must be absolute (`use crate::...`) because
`super` is not the module you expect once the file lives at the crate root.

## A collapsed leaf cannot both declare and import the same name

Collapsing `X/Enum.rs` into `X.rs` makes `X.rs` the module that must also
declare the sibling it used to import. The old line
`use crate::X::Reason::Enum as Reason;` now sits beside `pub mod Reason;`, and a
module and a type alias share the type namespace:
`E0255: the name 'Reason' is defined multiple times`. The same collision appears
as `pub mod Summary;` beside `use ...::Summary::Struct as Summary;`. It only
fires at the SAME module level - an alias like `...::Struct::Rust as RustStruct`
is harmless because the names differ.

Two repairs, chosen by how the name is used:

- Type position only (a variant field `Reason: Reason,`): drop the import and
  write the qualified path, `Reason: Reason::Enum`. One type spelling changes.
- The name is a value the body calls (`Summary::new()`, `Summary.Push(...)`):
  move that definition out of the module whose child carries the same name - the
  accumulator belongs in the sibling family that owns aggregates of its kind -
  and keep the import alias, so the body stays untouched.

Check it before the deferred build: list each new module's child `mod` names
against its import aliases and treat an exact intersection as E0255. Run the
same intersection as a NAMING test before the move: if the declaring module
already binds the candidate name (`use ...::Task::Struct as Record;`), then
`<Name>.rs` is unavailable there, and the answer is another semantic name or
keeping the current path - never renaming the alias to make room. A module named
`Type` collides the same way with a `type Type` alias, so a leaf that has to
keep a `Type` child gives the alias a different subject name
(`Recognizer/Type`).

## A leaf that repeats its directory: collapse onto the node

A leaf whose name only repeats the directory (`Configuration/Proxy/Proxy.rs`,
`Boot/Route/Metrics/Route.rs`) adds no distinction, but the repair is chosen by
what the directory already is, not by the leaf's own name:

- **The directory is a namespace with children and has no sibling `<Dir>.rs`** -
  the node has no canonical definition yet, so the leaf becomes it: write
  `<Parent>/<Dir>.rs` holding the item, keep `<Parent>/<Dir>/` for the children,
  and convert the parent's inline `pub mod Dir { ... }` block into
  `pub mod Dir;`. Move the block's `//!` doc to the new file's `//!`, its
  `pub mod` lines below it, then the item under its own `///`. Delete any
  `#[allow(clippy::module_inception)]` and its justification comment with the
  inception. Rewrite `Dir::Dir::Item` -> `Dir::Item` everywhere, including
  brace-group members (`Dir::{A, Dir::Struct as Alias}` ->
  `Dir::{A, Struct as Alias}`) and the `use` group that imported the inner
  module.
- **A sibling `<Dir>.rs` already owns a definition** - the directory is the
  subject's family and the leaf is its relation, so the LEAF is what is wrong,
  not the directory. Rename it to the operation it performs (`Ownership/Fn.rs`
  holding the read of the ownership record becomes `Ownership/Read.rs`) and
  leave the subject file alone.

Both repairs keep one definition per file. Do not fold the leaf's item into the
sibling `<Dir>.rs` when that file already holds a type: `enum Enum` plus `fn Fn`
in one file is two independent definitions, and the type is not the accessor's
implementation detail.

The operation-first alternative (`<Parent>/<Operation>/<Subject>.rs`) is legal
only when `<Parent>/<Subject>` is a pure namespace. Beside a sibling
`<Subject>.rs` it creates a unary directory whose one file's stem equals the
sibling's - the anti-pattern this tree rejects - so a card offering
"operation-first or collapse" has a third, correct answer whenever the subject
file is a definition: keep the family, rename the leaf.

## A `Macro.rs` leaf: rename the file, keep the identifier and the position

A `macro_rules!` identifier is the contract - every invocation spells
`stateful!` - so the file takes the semantic name (`ABI/Macro.rs` becomes
`ABI/Stateful.rs`) and the macro keeps its spelling, the same carve-out as a
`#[no_mangle]` export. Locate the file before editing it: a card or move ledger
that names a path is a hypothesis, and the same-named module often exists in
both crates.

Two checks before the move:

1. `grep -n 'macro_rules!'` and the invocation sites in the declaring module.
   `#[macro_use] mod X;` makes the macro textually available only BELOW that
   line, so the move is safe exactly when every expansion site is declared after
   it. Renaming the file and the `mod` line in place preserves the scope; no
   call site changes.
2. If an expansion site is declared ABOVE the `#[macro_use]` line, do not move
   the file: the fix is a `pub(crate) use <macro>;` export, a different change
   with its own visibility review.

`grep -rn '::Macro\b\|mod Macro'` finds the two places that must change - the
parent's `mod` line and any facade bullet that lists it - and nothing else,
because a macro module is never imported by path at its call sites.
