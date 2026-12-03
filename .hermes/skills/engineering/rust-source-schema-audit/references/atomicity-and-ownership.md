# Atomicity and ownership: deciding a file's class

The `atomicity` audit turns ARRT from a naming convention into a
specification: a class that is not decided mechanically is a preference. This
file is the decision table behind `--audit atomicity`, and the two mechanical
checks behind the advisory `--audit ownership`.

## The class table

| Class                | Structural test                                                                              | Verdict                                                          |
| -------------------- | -------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| root                 | the file is a target root read from the manifest (`Library.rs`, `Main.rs`, a `[[bin]] path`) | exempt: crate docs, lint gates, module declarations              |
| harness              | the module address contains a `Test` segment, or every recorded item is a test case          | exempt: cases, fixtures and guard are one cohesive unit          |
| generated            | the module invokes an item-level macro (`stateful!(..)`)                                     | exempt: the parser cannot see the names, so any count is a guess |
| atomic               | exactly one distinct definition, no child modules                                            | fine                                                             |
| with-relationships   | one distinct definition plus child module declarations                                       | fine                                                             |
| implementation       | no definition, no children, exactly one `impl` block                                         | fine: one atomic implementation unit                             |
| schema-index         | no definition, at least one child, and the `//!` doc carries a `Schema index:` line          | fine                                                             |
| documented-exception | more than one definition, every extra is a documented detail                                 | fine                                                             |
| facade               | no definition, at least one child, no `Schema index:` line                                   | violation: fold inline or declare the index                      |
| violation            | an extra definition that is not a documented detail                                          | violation: extract to `<Parent>/<Name>.rs`                       |

Report the class of every file, not only the violations. A zero whose classes
are not shown cannot be told apart from an audit that stopped counting.

## What is not a definition

- A struct's fields, an enum's variants, a trait's items, a complete trait impl,
  and the several `#[cfg]` arms of one item (dedupe by name and kind - only one
  arm exists per target).
- A test case (`#[test]`, `#[tokio::test]`, `#[rstest]`, `#[test_case]`). A test
  identifier is a discovery contract; a file of cases is one harness.
- `const _: () = assert!(..)`: an assertion on its entry. It parses with the
  identifier `_`, so a name-keyed count reports it as a definition unless it is
  skipped explicitly.
- A module declaration: structural, never a domain definition.

Count `impl` blocks separately from definitions. A file holding one impl and
nothing else is an implementation unit, not an empty facade; two or more impls
with no definition is a violation, because each impl is its own unit.

## Which definition is canonical

In a multi-definition file the canonical one is chosen in this order:

1. the definition referenced from outside the file;
2. otherwise the one carrying the house-style kind name (`Fn`, `Struct`,
   `Const`, ...) - the path is the name, so a semantic-named sibling is the
   deviation;
3. otherwise the first definition whose kind is not one a detail is written as
   (`Const`, `Static`, `Type`, `Macro`);
4. otherwise the first by line.

Order is load-bearing. Picking "the first fn" makes a documented `Const` export
look like the extra item, and a clean file is reported as a violation.

## The consumer test

A definition is an _implementation detail_ only when nothing outside its file
names it. Resolve `crate::`, `self::` and `super::` imports and body paths
against the module address and compare by **file**, not module, so a sibling in
the same file does not count as a consumer.

Blind spot: a use through a module alias (`use ..::Git as G; G::Fn`) is
invisible to a syntax parser. State it rather than guessing; the failure mode
is a shared item accepted as a detail, never a false extraction.

## The two doc markers

Both are read from the leading `//!` block by prefix, and both must name their
item:

- `Schema index:` - the file is the namespace over its children and holds no
  definition of its own. A declaration-only file without this line is a facade.
- `Implementation detail:` - one line per detail, naming the item and what uses
  it. An undocumented extra definition is a violation; a documented one that is
  referenced from another file is also a violation, because a shared item is
  not a detail.

Adding a marker is a decision, not a formality. Never add one to silence a real
violation. Never split a schema index because it exceeds a line count, and
never move its declarations into the crate root to delete a file.

## Ownership is advisory

`--audit ownership` never changes the exit code and CI does not select it:
placement is a product decision read from consumers and contracts. Two checks:

1. every top-level directory that holds Rust is a context the product map names
   (`aphrodite-source-relations`); a new top-level directory is a context the
   map has not agreed to yet;
2. no definition-bearing relation+subject address appears under two contexts.

Exclude `ABI/` (it mirrors core operations one file per exported symbol by
contract, so `ABI/Compress` beside `Content/Compress` is the boundary working)
and `Test` namespaces (a harness per context, not a second owner). A
module with no definition is a namespace, not a claimed key.

## Wiring an audit into the CI gate

This repo enforces that `.github/workflows/Check.yml`, `.cargo/config.toml`,
`Maintain/Check.sh` and `Maintain/CheckParity.py` agree, and the parity check is
itself a CI step. Adding a workflow step without the other three turns that
gate red before any code compiles.

- Blocking step: add the `ci-<name>` alias, a `SPEC` entry for the job and step
  in workflow order, and a `RunStep ... cargo ci-<name>` line in the matching
  `Check.sh` function. `CheckParity.py` compares the alias byte for byte with
  the `run:` line minus `cargo `, so keep the step a single line.
- Report-only step (`continue-on-error: true` in CI): mirror it as a
  `("script", <Function>)` SPEC entry whose function body is the literal
  command, invoked through a helper that prints the status and does not exit. A
  `RunStep` would fail the local run on a step CI deliberately ignores.
- Then prove it: `python3 Maintain/CheckParity.py` exits 0.

Land a new audit report-only first. A class census is new evidence; read it
once before letting it fail a build, and write the flip condition in the
workflow comment so the next person does not have to rediscover it.
