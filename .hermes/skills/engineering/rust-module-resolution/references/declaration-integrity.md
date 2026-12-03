# Declaration Integrity After a Relocation

The module SET must match the FILE SET. A relocation that moves files without
reconciling declarations and imports leaves one mechanical family of errors that
`cargo check` reports as E0255, E0428 and E0432. Repair that family in place -
never by renaming a file, moving one, adding a kind-only directory, or
manufacturing a suffix alias.

## The namespace rule that decides every fix

`pub mod X;` puts `X` in the TYPE namespace of the enclosing module. A
`use ... X::Enum as X` (or a bare `use self::X;`) then binds the same name in
the same namespace and rustc rejects it with E0255. The compiler's suggestion
`as OtherX` is wrong here: it manufactures a second name for one definition and
destroys the invariant that the path is the name.

`fn`, `const` and `static` live in the VALUE namespace, so
`Kilobyte::Const as Kilobyte` beside `pub mod Kilobyte;` collides with nothing
and is wanted. Never "clean it up" into `Const`.

## Three resolutions, in preference order

1. **Redundant import - delete it.** The sibling `pub mod` already puts the name
   in scope. `use self::{Go, JS, Python, Rust};`, `use self::Enrich;`,
   `use self::Table;`, `use self::{Prior, Walk};` and
   `Handle::{Failure, Lookup, Reply}` are all this case.
2. **Nested-kind shorthand - delete the alias and spell the full path at every
   use site.** `Protection::Enum as Protection` becomes `Protection::Enum` (the
   field type) and `Protection::Enum::Required`/`::Optional`;
   `Assessment::Enum as Assessment` becomes
   `Assessment::Enum::Skip`/`::Archive`; likewise `Document::Enum::Html`,
   `Hint::Enum`, `Source::Enum`, `Measured::Struct`, `Outcome::Enum`,
   `Budget::Truncation::Enum`.
3. **Const/static/fn alias - keep it.** It occupies the value namespace.

## Duplicate and missing declarations

- E0428 "defined multiple times": the same `pub mod X;` line appears twice in
  one file (often once at the top and once appended at the bottom). Delete the
  later one; the first is the canonical position.
- E0432/E0433 on a child path whose file EXISTS on disk: the declaration is
  missing, not the file. Add `pub mod X;` (or `mod X;` for a test battery) in
  the owning file's declaration block. Do not move the child file.
- A directory is not a module; a folder alone is E0583 for every file under it.

## Mechanical tell and verification

List the file's `pub mod` names and grep its `use` lines for those names. A name
on both sides is either a statement to delete (resolution 1) or an alias to
expand (resolution 2). A name that is a `const`/`static`/`fn` is safe
(resolution 3).

Gates, run from the crate root:

```sh
# no manufactured alias
grep -rn "as Other" crates/ --include=*.rs            # must print nothing
# no duplicate declaration in any edited file
awk '/^pub mod /{print $3}' <file> | sort | uniq -d   # must print nothing
# every declaration has a sibling file or folder
test -f "<dir>/X.rs" || test -d "<dir>/X"             # per pub mod X;
# none of the target error classes remain
cargo check -p <crate> --all-features --message-format=short 2>&1 \
  | grep -cE "E0255|E0428|E0432"                      # must print 0
```

Leave other error classes (E0433/E0425 outside the family, missing
`include_str!` assets) alone - they belong to their own repair wave.

## Scripting the batch

Apply the whole family with one Python pass and assert each anchor matches
exactly once before writing; a silent zero-match or double-match is the failure
mode of a hand-applied batch. Print one `OK <file>` line per file so a skipped
file is visible in the batch output rather than at the next compile.
