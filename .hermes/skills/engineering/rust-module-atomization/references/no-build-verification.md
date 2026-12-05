# Proving a Rust tree resolves without cargo

A card that forbids `cargo build|check|test|fmt` still expects code that
compiles. The gate is not "do not be wrong"; it is "do not touch the build".
Correctness is established by reading AND by executing a mirror of the logic
(see "Executable oracles" below) - reading is the floor, a mirror is the
ceiling - and the residual risk has to be stated in the handoff instead of
being hidden.

## Procedure

1. **Read every file you will edit in full, and every file you will call into.**
   Not the region - the file. A signature you half-remember is the usual
   source of an uncompilable edit.
2. **Confirm each symbol you reference exists in the tree.** `search_files`
   the definition before you write the call. Never invent a helper, a variant
   or a field because the design implies one should be there.
3. **Walk the resolution rules below for every non-trivial line.** Then run
   `scripts/rust-static-sweep.py <source root>` over the tree: it resolves
   every `pub mod` by the family-root-vs-index rule, flags a module or fn
   declared twice in one file, the column limit with the tree-wide banner
   excepted, a forbidden token, a mandated exact phrase that is absent, and
   unbalanced delimiters. A clean run is the floor; the oracles below are the
   ceiling.
4. **Mirror the logic and run the mirror over the real tree.** Resolution rules
   prove a file compiles; they prove nothing about what it does. See
   "Executable oracles".
5. **State the residual risk in the handoff.** One sentence: nothing was
   compiled, the mirror is not the crate, and the first job that runs
   `cargo check` is the real proof. Do not present reading as a green build.

## Name resolution

- A module and a type live in the same namespace; a `const` lives in the
  value namespace. So `pub Mode: Mode::Mode` is legal (field name in the field
  namespace, module then enum in the type namespace) and so is
  `pub const Mode: Mode = Defined;` (const in value, enum in type). An enum
  type name is *not* also a value, so there is no collision - unlike a unit
  struct, whose name occupies both namespaces.
- `use crate::X::Mode::Mode::Variant;` is valid: an enum variant is importable
  through its type path.
- An explicit `use` shadows a prelude trait. `use crate::Variable::Default;`
  makes `Default::Version` resolve to that module, not to `std::default::Default`.
  This is how a module named after a prelude trait stays usable - but it means
  `Default::default()` in the same file now refers to your module.
- `pub mod Mode;` beside a field of type `Mode::Mode` resolves because modules
  are in the type namespace. The first segment names the module, the second the
  enum inside it.
- A `use` of a brace group whose members resolve through two different crate
  roots cannot stay one statement; split it into one `use` per root.

## Coercions at call sites

These are the ones that read as type errors when you get them wrong:

- `&Vec<T>` -> `&[T]`, `&[T; N]` -> `&[T]`, `&PathBuf` -> `&Path` all happen
  by deref/unsize coercion **in function-argument position**. Passing `&Args`
  where `Args: Vec<&str>` and the parameter is `&[&str]` is correct.
- `.args(Args)` with `Args: &[&str]` works because `&&str: AsRef<OsStr>` via
  the blanket `impl AsRef<U> for &T where T: AsRef<U>`.
- `.envs(pairs)` with `pairs: impl IntoIterator<Item = (&str, &str)>` works for
  the same reason. `slice.iter().copied()` yields `(&str, &str)` because the
  tuple of references is `Copy`.
- A `Vec<(&str, &str)>` collected from a `&HashMap<String, String>` borrows the
  map; pushing a `&'static str` literal into it is fine, the lifetimes unify to
  the shorter one.
- `?` on `Result<T, String>` inside a function returning `Result<U, String>`
  converts the error only if the error types match - `format!(..)` in
  `map_err` is the usual way to get there from a `thiserror` enum.

## Derived trait availability

- `thiserror::Error` gives `Display`, so `.to_string()` and `format!("{}")`
  work on the error enum without an extra impl.
- `#[derive(Subcommand)]` on an enum used as `Option<Verb>` is fine; clap
  accepts an optional subcommand field.
- `Parser::try_parse_from(&Vec<String>)` is accepted: `&String: Into<OsString>`
  via the `AsRef<OsStr>` blanket impl, and `&String: Clone`.

## Executable oracles

Reading proves a file resolves; it does not prove the logic is right. A card
that forbids the build still leaves you free to *model* the code and run the
model over the real tree - stdlib Python, no crate touched - and that is what
catches the defects reading walks past. Every defect class listed further down
was found this way after a careful read had already passed the file.

1. **Port the algorithm, run it on real data, diff the predicted output.**
   Rewrite the function under test line for line in Python (same branches, same
   constants, same order), feed it the actual repository through `os.walk`, a
   read-only `git ls-files` / `git log`, and compare the predicted result
   against what the card says the command must print. A whole-table diff is
   readable at a glance; a count alone hides the row that moved.
2. **Port a scanner and assert byte-exact round trip.** Read the file, join the
   lines back, assert `"\n".join(lines) == original`. Then mutate one entry at
   a time and assert the only difference is the span you meant to replace and
   the line count is unchanged. That is what proves "touches the version token
   and nothing else" for the whole corpus, not one sample.
3. **Port a parser and feed it the spec's refusal cases.** Every "refused, not
   guessed" sentence in the card is a test case: a value on a continuation
   line, a range where a version is expected, a lenient-JSON manifest, an
   empty file. Build one synthetic fixture holding the good and the bad form
   side by side and assert the entry set is exactly the good ones.
4. **Mirror the serialiser and reproduce an existing file byte for byte.** When
   a write re-renders a document, re-render an untouched file already in the
   tree and assert output equals input. One assertion proves the indentation,
   the separators, the trailing newline and the "write nothing when unchanged"
   branch at once.
5. **State the residual risk** as in step 5 above: the model is not the crate.

The oracle is code too. When it reports a mismatch, verify its own arithmetic
before believing the target is wrong - compare per line or at the exact span,
never with a whole-text `replace(..., 1)`, which substitutes the first
occurrence in the FILE rather than the one you meant, and reports a defect
that is not there. A false positive costs a rewrite of correct code.

## Verifying a dependency's API without a registry checkout

A signature recalled from memory is the usual cause of an uncompilable call,
and there may be no `~/.cargo/registry/src` copy to grep. Fetch the published
crate instead: `https://static.crates.io/crates/<name>/<name>-<version>.crate`
is a gzipped tar, so
`tarfile.open(fileobj=BytesIO(urlopen(url).read()), mode="r:gz")` extracts the
exact source of the version the workspace pins. Grep it for the field or
method you are about to write - that is how you learn a path field is
`Vec<u8>` and not `&str`, or that a formatter already exposes the indent
option you were about to hand-roll. Prefer the API you can see over the API
you remember.

## Defect classes a mirror catches

- **A path-prefix predicate ported from a language with a sentinel root.** A
  root of `.` means "the tree root", so it must normalise to the EMPTY prefix
  before any `starts_with` test; a literal dot matches no path and silently
  drops every file directly under that root - the pass still runs, the table
  is just short. Compare the ported normaliser against every root the policy
  actually ships, not against the one you assumed.
- **A line scanner that reads a table's continuation line as a declaration.**
  In an INI/TOML-shaped file the field lines of a multi-line inline table look
  exactly like declarations (`version = "1.2.3",`). Track open-brace depth,
  ignoring braces inside quoted strings and escaped quotes, and read no line as
  a declaration while a table is open. Without it the scanner invents an entry
  named after the field - a guess, which is precisely what the card forbids.
- **A refusal that is only checked at write time.** If the recorded line no
  longer holds the token, the write must return false rather than search the
  file for it; the mirror's mutation loop is what proves that false path
  exists and is reached.

## When you cannot compile, choose the boring construct

The forbidden build removes the safety net, so spend the budget on certainty
instead of cleverness. Prefer a construct whose validity you can argue from the
language rules to one that depends on a stabilisation you are only fairly sure
of: a `match` on `chars().next()` over `starts_with(['=', '~', '^'])`, a plain
`match` over a let-else with a nested enum pattern, `split(|c| ...)` over
`split([...])`. Each swap costs one line and removes a compile error you cannot
see.

## What reading cannot prove

Say so rather than implying otherwise:

- Macro expansion, `#[cfg]` selection and feature-gated items.
- Trait coherence and blanket-impl overlap.
- Whether a dependency is actually in the resolved feature graph (a
  `{ workspace = true }` entry proves the workspace declares it, not that the
  crate's target uses it).
- Anything behind a `build.rs`.
