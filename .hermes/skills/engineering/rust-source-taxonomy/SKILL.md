---
name: rust-source-taxonomy
description:
    "Use when designing, naming, reviewing, or placing atomic Rust definitions
    in the reverse-relational Source tree. Canonical owner of the source schema,
    nameless exports, and file-directory pairing."
version: 1.1.1
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-source-taxonomy
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills:
            [
                rust-module-atomization,
                rust-module-resolution,
                rust-semantic-migration,
                rust-source-schema-audit,
                aphrodite-source-relations,
            ]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
    branches:
        - Development
owns:
    - Atomic Reverse-Relational Taxonomy (ARRT) and canonical naming grammar
    - Atomicity, kind-named exports, relation ordering and exceptions
    - Semantic key uniqueness and normalization rules
depends_on:
    - aphrodite-orientation
    - aphrodite-boundaries
supersedes: []
verification:
    source_of_truth:
        - .hermes/skills/engineering/rust-source-taxonomy/SKILL.md
        - crates/aphrodite/Source/Library.rs
        - crates/aphrodite-hermes/Source/Library.rs
mutation_level: read-only
---

# Atomic Reverse-Relational Taxonomy (ARRT)

## Authority and intent

The filesystem is a semantic schema, not a catalog of Rust syntax and not a
literal SQL database or runtime ORM. A source definition has one canonical
address; its path expresses what it means, its declaration expresses what kind
of thing it is. This skill supersedes the directory-first layout and
kind-filename requirements of the previous house-style refactor, not the
functional style, feature gates, safety boundaries or public wire contracts.

The tree implements this schema: 1,442 files across the two `Source/` roots,
zero `mod.rs`, and zero kind-named filenames (the two `Type.rs` files name the
domain concept, not a Rust kind). Do not silently relocate an entire subsystem
when asked to fix a bug. For an authorized layout migration use
rust-semantic-migration. Read aphrodite-source-relations for the
product-specific ownership map.

## The canonical key

```text
Source/[Context]/[Operation]/[Relation...]/Subject.rs
Context::Operation::Relation::Subject::Kind
```

All bracketed dimensions are optional. Subject is the mandatory terminal
semantic name. Context is retained only when it is a meaningful bounded context
or interface/feature boundary. Order specific predicates and operations before
the subject or broader relation they qualify. Read a path from left to right as
a query: Parse / Record / Git = parse a record of Git content. This is
operation/relation-first within an optional context, not a blind reversal of
every directory string. A record, a policy or a request without an operation can
start with its defining relation.

One owner, one canonical address. The physical key omits Kind unless two
independent definitions actually collide; resolve a collision by a meaningful
relation (e.g. Decode/Request vs Request, Classify vs Class, Register vs
Execute), never by adding a kind-only directory or inventing a meaningless
suffix. Do not confuse an operation on a subject with a relationship that
belongs to that subject. Use the same axis vocabulary across comparable
families; transpose only where the semantic relationship is proven.

Examples (paths relative to Source, proposed not yet landed):

| Legacy                                      | Canonical proposal                 | Export |
| ------------------------------------------- | ---------------------------------- | ------ |
| Preview/Builder/Code.rs                     | Content/Preview/Code.rs            | Fn     |
| Preview/Detector/Git.rs                     | Content/Detect/Git.rs              | Fn     |
| Preview/Parse/Git/Record/Fn.rs              | Content/Parse/Record/Git.rs        | Fn     |
| Preview/Parse/Git/Record/Struct.rs          | Content/Record/Git.rs              | Struct |
| Preview/Summary/Git/Struct.rs               | Content/Summary/Git.rs             | Struct |
| StructExtract/Recognize/Rust/Function/Fn.rs | Content/Recognize/Function/Rust.rs | Fn     |
| Stage2/Reduce/Build/Classify/Enum.rs        | Content/Class/Build.rs             | Enum   |
| Stage2/Reduce/Build/Classify/Fn.rs          | Content/Classify/Build.rs          | Fn     |
| Schema/Compress/Fn.rs (Hermes)              | Tool/Schema/Compress.rs            | Fn     |
| Tool/Registry/Compress/Fn.rs (Hermes)       | Tool/Register/Compress.rs          | Fn     |
| Tool/Compress/Fn.rs (Hermes)                | Tool/Execute/Compress.rs           | Fn     |

The map is conceptual; verify definitions, imports and contracts before
assigning paths. For example, Git status and Git log are different subjects if
they have independent formats; use Status/Git and Log/Git only where the
ownership actually matches. Do not infer identity merely from a shared word.

## Branching and the lint gates

A decision is a `match`, never an `if let`: every branch keeps a named arm -
including an empty `_` / `None` arm - so a debug statement can be added to that
arm later without restructuring the decision. `clippy::single_match` is
therefore allowed crate-wide in every crate root (`Source/Library.rs`,
`Source/Main.rs`, each `examples/*.rs` and `tests/*.rs`), beside the
`non_snake_case` / `non_upper_case_globals` gates the PascalCase house style
needs. Each root carries all of them: an example or an integration test is its
own crate, so a library root's allow does not reach it, and
`cargo clippy --workspace --all-targets` lints them separately. A nested `if`
whose only body is a binding (`if Cond { if let Some(X) = Y { ... } }`) is the
one place the rule reshapes code: keep the outer `if` and make the inner
decision a `match`, so the arm still exists to grow into.

A clippy count is not the size of the debt. `cargo` aborts the remaining targets
once the first one fails, so a run that stops inside `aphrodite`'s lib test
never reaches the examples, the integration tests or `aphrodite-hermes` - a
measured "10 diagnostics" became 190 plus three more roots on the next pass. Fix
the visible batch, re-run, and expect the next batch before claiming the gate is
close.

## Atomicity and nameless exports

Rust has no anonymous/default export. A kind identifier is the house-style
equivalent: the module's path supplies its semantic name. For ordinary
independent definitions the export is exactly one of Fn, Struct, Enum, Trait,
Const, Static, Type, Union or Macro, as supported by Rust's actual namespace and
macro rules. Do not name a free function ParseGit or put it in Fn.rs. The rule
renames an existing item, not only a new one: a `const Marker` or a
`const Vocabulary` becomes `pub const Const` in `Marker.rs` / `Signal.rs`, and
the old name is recovered at each call site with a local alias
(`Segment::Marker::Const as Marker`, `Signal::Const as Vocabulary`) so no body
identifier moves. A leaf whose only item is a const or a static follows the same
shape - the legacy `Subject/Const.rs` holding a named const becomes
`Subject/<Name>.rs` holding `Const`, never `Subject/Const.rs` holding `<Name>`.
A pre-existing leaf that still keeps a semantic item name is a deviation to
repair, not a precedent to copy. Three variants decide the filename, and the
choice is made from the directory, not from the const's old name. When
`Const.rs` sits under a directory that already names the thing
(`Section/Label/Table/Const.rs`), the kind directory collapses onto that subject
and the file is `Table.rs` holding `Const` - the directory named it, so the old
const name is the redundant dimension. When `Const.rs` holds two or more
independently-named consts (`Prompt/Const.rs` with `Fallback` and `Shipped`), it
expands to one file per const, `Prompt/Fallback.rs` and `Prompt/Shipped.rs`,
each holding `Const`; the call sites recover both names with local aliases. When
the const's directory is already claimed by a sibling definition
(`Forward/Policy/Struct.rs` beside `Forward/Policy/Const.rs`), `Policy.rs` goes
to the type and the const takes a child named for the VALUE's subject
(`Forward/Policy/Shipped.rs` holding `Const`, called as
`Policy::Shipped::Const as RetryPolicy`) - the same rule that turns
`Registration/Const.rs` holding `static Registration` into
`Registration/Published.rs`, and the reason a leaf already named `Const` still
must not live in `Const.rs`. A const used only by the one function beside it is
that function's implementation detail and may stay in its file as a documented
exception. The same rules apply when the consts are not in a `Const.rs` at all:
a kind leaf that also holds the entry fn (`Port/Fn.rs` with `const Cache` and
`const Token`) still gives each const with a SECOND consumer its own
`<Parent>/<Value>.rs` holding `Const`, because sharing is decided by consumers;
only the const used by the one fn beside it stays. The parent declares
`pub mod Cache;` and aliases the value back in the same file
(`use self::Cache::Const as Cache;`) - legal, because the module holds the type
namespace and the const the value namespace.

That namespace split is also a trap in the other direction, and it is the single
largest source of compile errors after a relocation wave. `pub mod X;` puts `X`
in the type namespace, so a `use ... X::Enum as X` in the same module is a
duplicate definition (E0255), and every `X::Variant` at a use site then resolves
to the module and fails as "expected type, found module" (E0573) or "cannot find
variant" (E0531) - one bad alias line manufactures four to eight downstream
errors in the same file.

**Hard prohibition: never resolve a module/import name collision with
`as Other*`.** Not `as OtherEnum`, not `as OtherStruct`, not any second name for
one definition. A second name destroys the invariant that the path is the name,
and the alias is what the next reader deletes by mistake. The compiler offers
this suggestion for E0255/E0573 and it is wrong every time: sweep with
`grep -rn "as Other" <source root>` and treat every hit as a manufactured alias
that must be removed, not renamed. Exactly three resolutions are legal, in this
order:

1. **Delete the import** when the module name is already in scope.
   `use self::{Prior, Walk};` after `pub mod Prior; pub mod Walk;`, or a bare
   `use self::Enrich;` after `pub mod Enrich;`, is pure redundancy.
2. **Delete the alias and write the qualified path** at the use sites:
   `Protection::Enum::Required`, `Assessment::Enum::Skip`,
   `Budget::Truncation::Enum`. The full path IS the address.
3. **Keep it** only when it aliases a CONST, STATIC or FN, which live in the
   value namespace and collide with no module - measured with `rustc`:
   `use self::X::Fn as X;` beside `mod X;` compiles, while
   `use self::X::Enum as X;` is E0255. "Does not collide" is not "is house
   style": when the module name is already in scope the alias is still redundant
   (rule 1), so a green build is not permission to keep it.

Sweep with `grep -rn "as Other" <source root>` - every hit is a manufactured
alias - and check each module file for a name declared twice
(`awk '/^pub mod /{print $3}' <file> | sort | uniq -d`), which is E0428 and
survives every file-existence check because both declarations resolve to real
files.

A fourth case is decided by the family root's own doc. When the facade
enumerates its children ("Two items, because they answer different questions:
`Policy/` ... and `Iter/` ..."), a stray const belongs IN the root file beside
those declarations, not in a new `<Value>.rs` sibling: the root already holds
the node's definition slot, the directory named the const's subject, and folding
keeps the doc's count true without editing prose the migration may not rewrite.
Split a sibling only when the root file is already claimed by a definition whose
subject the const is not (`Key/Chunk/Fn.rs` claims `Chunk.rs`, so the const
takes `Chunk/Suffix.rs`). Read the facade doc before choosing - the file layout
it describes is a constraint on the collapse, not commentary on it. Keep
visibility at the minimum necessary; nameless does not mean public.

One file owns one independent semantic definition, including a private one. A
struct's fields, enum's variants, a trait's required items and a complete trait
impl are inseparable constituents of one definition, not separate files. An
inherent impl can contain one independent method per file where legal; method
names remain meaningful because a receiver cannot have many methods all named
Fn. Keep a trait impl whole, including its associated types and constants. Split
independent helpers, statics and constants; a function-local binding/constant is
not a module-level export. Preserve attributes and docs with the item. Existing
co-located private implementation details may require an explicit, justified
migration exception until safe extraction is proven; the exception is written,
not implied - the file's `//!` doc gains one line beginning
`Implementation detail:` naming each item and what uses it, and an undocumented
extra item stays a violation.

Module declarations are structural, not additional domain definitions. One
atomic module may contain its item plus declarations of child modules. A crate
root, build script, or explicit test harness is a special structural entry, not
an ordinary leaf. Preserve Rust main, trait method spellings, external
SDK/proc-macro pins, no_mangle/export_name ABI symbols, generated bindings,
serialization field names, tool strings and protocol names. Test identifiers are
not mechanically renamed to Fn: preserve discovery and test-name sets. Prefer
atomic new test cases and retain cohesive existing harnesses where splitting
would disturb test identity or fixture behavior.

An exported symbol is the one leaf whose item does not take the kind name. A
`#[no_mangle]` / `#[export_name]` item IS the wire contract - cbindgen, the
generated bindings and every host that binds the name by string read the
identifier, not the path - so the FILE takes the domain name and the item keeps
its real spelling: `ABI/Hooks.rs` holding `pub extern "C" fn aphrodite_hooks`,
`ABI/FreeString.rs` holding `aphrodite_free_string`, one file per symbol. The
same holds when the symbol is snake_case in a small standalone dylib crate: the
file name carries the semantics, the identifier stays untouched. State the
exception in the context root's own doc (`ABI.rs`), because a reviewer who sees
a named item in a kind-named tree will otherwise "repair" it into `Fn` and
silently move the symbol. Never add `#[export_name]` to a differently-named item
merely to reach the house-style identifier: the rename buys a cosmetic path and
puts the contract one attribute typo away from a missing export.

### The three file classes

Every file in the tree is exactly one of three classes, and the class decides
what may be split:

1. **Atomic definition** - one independent definition under a kind-named export
   (`Content/Parse/Listing.rs` holding `pub fn Fn`). The default, 866 files.
2. **Atomic definition with relationships** - one definition that owns its
   subordinate relations as children (`Session.rs` beside `Session/State.rs`,
   `Session/Catalog/Marker.rs` beside `Session/Catalog/Marker/Entry.rs`). The
   root file is the entry answer, the children are its relations, and splitting
   the root into kind files to lower a line count breaks the family the path
   describes. 200 files.
3. **Schema index** - a file whose only job is to declare and document its
   children (`Source/Library.rs`, `Source/Session.rs`): `pub mod` lines plus a
   `//!` block, no independent definition. It is a legitimate exception to
   one-definition-per-file and **must not be split to satisfy a line count**, a
   depth metric, or a reviewer's "too many declarations" note. Declare it: the
   file's own `//!` doc carries a line beginning `Schema index:`. 43 files carry
   that line today, and `Maintain/SourceSchema` classifies a file as a schema
   index only when the line is present - an undeclared index reads as an
   atomicity violation.

The census is not a target. `--audit atomicity` prints the class table (atomic,
with-relationships, schema-index, documented-exception, implementation, harness,
generated, root, and `facade`/`violation` when non-zero) so a new file can be
placed deliberately instead of discovered as an outlier. A schema index is a
class, not a violation. Measured today: 1,442 files, 0 violations.

## File over directory

```text
Parse.rs
Parse/
    Git.rs
    Record/
        Git.rs
```

The canonical atomic file sits beside (above in the logical hierarchy) its
same-named subordinate folder. It is not nested inside its own folder as Fn.rs,
Struct.rs or mod.rs. A directory only represents an actual relation or necessary
namespace. Inline declaration-only namespace blocks in the nearest existing
owning module/root remove empty facade files where practical. Do not add
generated indexes, custom path resolution or aliases merely to make the count
smaller. See rust-module-resolution for exact Rust mechanics.

If a node has both a canonical definition and children, prefer Node.rs and
Node/Child.rs. Do not also create Node/mod.rs. If a node is only a namespace,
prefer inline mod Node { ... } in its owner; a named declaration-only Node.rs is
a documented exception when required for visibility, manageable review
boundaries or tooling. Never create an empty facade as a reflex, and declare the
exception in the file itself: a declaration-only `Node.rs` carries a `//!` line
beginning `Schema index:` that names the namespace it provides. That line is
what separates a legitimate index from a facade - `rust-source-schema-audit`
reads it, so an undocumented namespace file is a violation, not a judgement
call. An inline namespace still owns its children on disk at
`<Owner>/<Node>/<Child>.rs`: `Transport.rs` holding
`pub mod Body { pub mod Capped; }` resolves `Body::Capped` from
`Transport/Body/Capped.rs`. The directory exists with no facade file, and that
is the finished form - not a missing `Body.rs`.

A family with an entry point plus its relations is ONE subtree, not sibling
relation directories: `XML.rs` (the entry answer) beside `XML/Classify.rs` and
`XML/Document.rs`. Reading a card's
`<Subject>/<Relation>/Fn.rs -> <Relation>/<Subject>.rs` row literally scatters
that family across three addresses and manufactures two unary relation
directories, which the minimal-path normal form rejects. Keep the subject as the
family parent, keep the entry beside its folder, and record the deviation from
the map row instead of following a wrong mapping.

The diagnostic is mechanical: a relation directory holding exactly one file,
whose name is the subject of a sibling `<Subject>.rs` entry in the same parent,
is the anti-pattern. `<Context>/Parse/<Relation>/<Subject>.rs` repeated once per
relation beside a `<Context>/Parse/<Subject>.rs` entry is one machine, not five
relations - write `Parse/<Subject>/<Relation>.rs` instead. Apply the diagnostic
to a PROPOSED row as well as the landed tree - a candidate
`<Parent>/<Relation>/<Subject>.rs` beside a `<Parent>/<Subject>.rs` candidate is
the same anti-pattern - and do it before the first `mv`: once the files are
scattered, every unary relation directory looks individually defensible and the
shape survives review.

The check is one command per parent, and it is worth running over the whole tree
before designing a wave:

```sh
for d in Source/*/*/; do
	n=$(ls "$d" | wc -l)
	[ "$n" = 1 ] && echo "$d $(ls "$d")"
done
```

Read the output against the sibling files: a single-file directory whose stem
matches a sibling `<Stem>.rs` is the anti-pattern; a single-file directory whose
stem matches nothing beside it is a real relation and stays. Recurse one level
for deeper families.

**An audit that praises a family is not evidence that the family is correct.** A
review can call a subtree "the strongest implementation of the proposal" while
it is nine unary relation directories, and in the same breath propose
transposing the one family that already has the right shape - because the review
matched path strings against its own reading of the grammar instead of applying
this diagnostic. Run the command on every family an audit names, in both
directions: confirm the ones it praises and the ones it wants moved. A family
that is already `Subject.rs` beside `Subject/{Relation,Relation}.rs` is the
finished form; "normalise it to match the other family" would create the defect
it claims to remove.

A relation that holds both an operation and the value it produces
(`X/Relation/Fn.rs` beside `X/Relation/Struct.rs`) likewise does not become two
relation directories. The value type moves to the type-level relation the family
already shares (`Record/Git.rs` beside `Parse/Record/Git.rs`), or the producer
takes the verb (`Event` enum beside `Classify` fn); the operation keeps the
subject-parented address. Both halves of such a pair cannot share one path, and
neither may be given a kind-only directory to separate them.

Which half keeps the legacy name follows the WORD, not the file kind: when the
legacy relation name is a NOUN the value keeps it and the operation takes a verb
child (`Gate.rs` beside `Gate/Resolve.rs`, `Plan.rs` beside `Plan/Build.rs`);
when it is a VERB the operation keeps it and the value takes a noun sibling
(`Engine/Assessment.rs` beside `Engine/Assess.rs`). Do not hang a noun file
under a verb directory just to preserve the old spelling.

A contest the word does not settle is settled by the tree. When a family root is
claimed at once by the entry operation and by the value it produces
(`Build/Fn.rs` reading `Build/Struct.rs`), read an already-migrated sibling
family before choosing: the landed wave puts the entry `Fn` at the family root
and each subordinate value at a subject-named child, so `Build.rs` holds `Fn`
and the stamp becomes `Build/Stamp.rs`. Name that child from the value's own doc
(`The compile-time stamp of the dylib`), never from its kind - `Struct.rs`
holding `struct Struct` is the deviation, `Stamp.rs` holding `Struct` is the
repair - and record the deviation from a map row that said `<X>` stays `<X>`.

## Vocabulary and placement

Use PascalCase, full words, singular nouns and present-tense verbs. Acronyms
remain uppercase (ABI, JSON, HTTP, LLM, URL, ID, CCR); respect protocol names
and external identifiers. Use Configuration not Config, Environment not Env,
Directory not Dir. Use established technical terms (Rust, Git, XML, JS). Common
operations: Detect, Parse, Classify, Resolve, Render, Preview, Reduce, Extract,
Read, Write, Get, Set, Insert, Remove, Evict, Apply, Register, Execute. Common
relations: Record, Summary, Request, Response, Outcome, Policy, Guard, Limit,
Entry, Event, Target, Source, Schema, Identity, Registry, Catalog. Use a noun
only when it denotes an actual domain concept. A directory named Fn, Struct,
Enum, Const, Impl, Utility, Common or Helper is not an owner. State, Type, Entry
and Error are legitimate when their actual meaning is clear, not when used as
unqualified dumping grounds.

A new independent definition starts with its semantic question, not with its
Rust syntax. Find the existing family, establish context/operation/
relation/subject, remove dimensions already implied by the parent, check
uniqueness in both exact and case-folded form, choose the kind identifier, then
decide the nearest owner for module declarations. A move without a clear benefit
stays out of scope. Never merge independent definitions solely to hit a
file-count target.

## Relational normal forms (architectural analogy)

- Atomic: one independent definition per file.
- Keyed: the semantic key identifies exactly one declaration; no alias paths or
  duplicate operation/subject combinations.
- Non-redundant: no component repeats a parent or just names the Rust kind.
- Independent: transport, runtime, content and session lifetimes are not
  collapsed merely because they share vocabulary.
- Minimal: shortest unambiguous semantic path, not shortest string. An extra
  dimension earns its place only through ownership, distinction, visibility or a
  real feature/lifecycle boundary.
- Referential integrity (the seventh invariant): **every definition is reachable
  through exactly one canonical semantic address in its applicable target
  graph.** Reachability and uniqueness are different claims - a definition can
  be reachable twice (a shim, a re-export, an `as Other*` alias) or reachable
  zero times (a child file no parent declares). The filesystem shape cannot
  express this dimension: the six mechanical audits (declaration, collision,
  import, reachability, atomicity, ownership) each answer one half of it and
  none answers both. Its absence is what produced the 49 compile errors in the
  wave that landed this tree - every one of them a path that resolved to the
  wrong address or to no address.

Do not turn this analogy into a runtime ORM, registry macro, generated module
graph or filesystem database. Static Rust modules remain the implementation.

## Local claim-to-test matrix

| Claim                      | Evidence source                                       | Test                                                             | Pass condition                               | Failure response                   |
| -------------------------- | ----------------------------------------------------- | ---------------------------------------------------------------- | -------------------------------------------- | ---------------------------------- |
| Unique semantic keys       | Proposed move ledger                                  | Case-folded destination and FQN comparison                       | No collision                                 | Reclassify by actual meaning       |
| Atomic implementation      | Rust item inventory                                   | Inspect syntax and independent definitions                       | One item or documented indivisible exception | Split or document blocker          |
| No kind-stutter            | Source paths and resolved items                       | Compare module paths before/after                                | No new kind-only leaf directory              | Remove redundant dimension         |
| Canonical file over folder | Module graph                                          | Check file/child pairing                                         | Exactly one owner per namespace              | Resolve conflict                   |
| External contract          | Baseline ABI, wire and test manifests                 | Compare against candidate                                        | Unchanged unless separately authorized       | Stop migration                     |
| Referential integrity      | `Maintain/SourceSchema` audit + `grep -rn "as Other"` | `--audit declaration,collision,import,reachability`; alias sweep | 0 violations, 0 alias hits                   | Repair the address, never alias it |
