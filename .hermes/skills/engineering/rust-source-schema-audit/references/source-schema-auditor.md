# The `syn` auditor for the four structural invariants

`Maintain/SourceSchema` is the instrument for the mechanical half of this audit.
It parses every `Source/` root with `syn` and answers the structural questions
the compiler answers badly or not at all. It replaced the four advisory Python
checkers that shipped with the migration; those are deleted, not deprecated -
they tested a declared file's existence, guessed reachability from ancestor file
names, inspected only `use crate::` paths, and compared line multisets. Do not
reintroduce them: if an old instruction names one, answer with this tool.

## Command

```sh
cargo run --manifest-path Maintain/SourceSchema/Cargo.toml -- \
	--root crates/aphrodite/Source \
	--root crates/aphrodite-hermes/Source \
	--format markdown | json \
	--audit declaration,collision,import,reachability
```

Exit `1` on any violation (or an unparsable file), `0` on a clean tree, `2` on a
malformed command line. That exit code is the CI contract: do not wrap the tool
in a script that swallows it.

## The four audits

| Audit          | Question                                                                                               | Compiler error it pre-empts                                            |
| -------------- | ------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------- |
| `declaration`  | does each module's `mod X;` set equal the child files and directories on disk, with no duplicate name? | E0428 (duplicate), E0761 (`X.rs` and `X/mod.rs`), E0583 (missing file) |
| `collision`    | does a `use .. as X` bind a name a sibling `mod X` owns, or that another `use` binds?                  | E0255, E0252                                                           |
| `import`       | does every `use` path and every fully-qualified body path resolve?                                     | E0432, E0433                                                           |
| `reachability` | is every `.rs` file reachable from a target root by declaration alone?                                 | none - the file is silently never compiled                             |

`atomicity` and `ownership` are implemented. `atomicity` classifies every file
and prints the census beside the violations; `ownership` is advisory and never
contributes to the exit code. Contract review remains manual. The class table
behind both lives in [atomicity and ownership](atomicity-and-ownership.md).

## The tree model it implements

Read the output against this model, and build fixtures to it:

- **File per module, no `mod.rs`.** `Content/Parse.rs` declares `Parse/Git.rs`;
  a node with both a definition and children is `Node.rs` beside `Node/`.
- **An inline facade still owns a directory.** `Transport.rs` holding
  `pub mod Body { pub mod Capped; }` resolves `Body::Capped` from
  `Transport/Body/Capped.rs`. The directory exists with no facade file, and that
  is the finished form.
- **Target roots come from the crate manifest** (`[lib] path`, `[[bin]] path`),
  not from file names. `Source/Bin/SetupHelper.rs` is a bin root; without the
  manifest read it would be reported as an orphan.
- **One file can belong to two targets.** `Source/Boot.rs` is declared by both
  `Library.rs` (lib) and `Main.rs` (bin). A `crate::` path in such a file means
  either root, and the declared-name set of a shared directory is the union over
  every target. Check a lone `crate::` failure by hand before believing it.
- **Standalone crate.** Its `Cargo.toml` carries an empty `[workspace]` table,
  so `cargo check --workspace` never builds it and the root manifest needs no
  `exclude` entry.

## Reading a zero

The Markdown header prints files, modules, definitions, declarations, imports
and body paths, plus the number of modules that invoke a macro at item level. A
zero with those counters (thousands of imports and body paths on the Aphrodite
tree) is evidence; a zero without them is an empty run.

Blind spots, each a deliberate silence rather than a guess: item-level macros
(`stateful!(..)` defines names no parser sees, so an unresolved _final_ segment
in such a module is not reported), `cfg` (every declaration counts whether or
not its gate is on), associated items (`Struct::new` after a type name is
accepted without checking the impl), glob imports (an unknown _first_ segment in
a module with `use ..::*` is not reported), cross-crate interiors (only the
crate name is checked against the manifest), and `#[path]` child directories.

## Proving the auditor still works

A green auditor that cannot reproduce the bug it was written for is not done.
The tests under `Maintain/SourceSchema/tests/` replay the exact bytes of the
files that shipped the breakage, inside the **minimum declaring chain** each one
needs: the auditor follows declarations, so a snippet dropped in with no
declaring parent is reported as an orphan instead of as the failure under test.

- Copy the fixture from history, do not retype it:
  `git show <commit>:<path> > tests/fixtures/<case>/Source/<path>`, then prove
  identity with `git show <commit>:<path> | shasum` against `shasum <fixture>`.
- Keep a `clean/` fixture that must report zero. Without it the suite proves
  only that the tool complains.
- Assert the count _and_ the detail text, and assert the deliberate non-reports
  (below) - a count alone cannot tell a namespace-aware audit from one that
  flags every alias.

## A non-finding worth knowing

`use self::X::Fn as X;` beside `mod X;` compiles. A function binds the value
namespace and the module the type namespace, so the collision audit correctly
stays silent; only a type-namespace target (struct, enum, trait, type alias,
union, module) is E0255. The alias is still redundant house style - delete it
under `rust-source-taxonomy`'s rule 1 - but do not report it as a collision and
do not "fix" a tree that compiles.
