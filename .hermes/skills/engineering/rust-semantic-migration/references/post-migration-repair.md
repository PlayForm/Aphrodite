# Post-migration repair

The wave that runs when a relocation shipped and the tree does not compile.
This is a repair programme, not another migration: nothing here moves a family
on purpose, and the improvements the person actually asked for are gated behind
it.

## Measure the failure yourself before writing a single card

A pasted compiler log, an issue comment or an external audit is a hypothesis.
Re-run the failing command at `HEAD` and count:

```sh
cargo check -p <crate> --all-features --message-format=short 2>&1 \
  | grep -E '^error|error\[' | sed 's|.*Source/||' | sort | uniq -c | sort -rn
```

That histogram is the card decomposition. Print the total and the site count;
a log that says "49 errors" may be 41 sites across 15 files, which is three
cards and not fifteen. Never brief a card from a log you did not reproduce -
the tree may have moved since, and the first card then "fixes" an error that is
already gone.

## The four error kinds, and the order they are fixed in

Every mechanical relocation leaves exactly these. Fix them in this order and
count each kind, because a count per kind is what tells you whether the wave is
mechanical or whether the layout is genuinely wrong.

| Kind | Symptom | Repair |
| --- | --- | --- |
| **Missing declaration** | a file exists, nothing declares it; `E0583`, or a module silently absent from the graph | add `pub mod X;` to the nearest owning module - never by creating `mod.rs` |
| **Stale path** | `E0433` "cannot find `X` in `Y`", `E0425`, an `include_str!` that cannot read | repoint to the item's CURRENT address; do not re-root the old string |
| **Half-applied conversion** | one site uses the kind-named export, its callers still use the legacy name | finish the conversion at the callers, never revert the converted side |
| **Genuine design break** | two independent definitions want one address, or a definition has no meaningful subject | a meaningful relation; never a kind-only directory or a suffix. If the only honest fix is a package split, stop and say so |

## The dominant family: a module and an alias fighting over one name

In a reverse-relational tree this is usually the largest single class, and it
looks like six different bugs until you read it as one. `pub mod X;` owns the
type namespace; `use … X::Enum as X` tries to bind the same name; rustc reports
`E0255` on the alias and then `E0531`/`E0573`/`E0574` at every use site, because
those sites now resolve `X` to the module.

One bad line, four to eight errors. The three legal resolutions and the
`as Other*` prohibition are in `rust-source-taxonomy` (Atomicity and nameless
exports) - apply them there rather than inventing a local variant.

Probes that make the family countable:

```sh
grep -rn 'as Other' crates/ --include=*.rs              # manufactured aliases: must print nothing
awk '/^pub mod /{print $3}' <file> | sort | uniq -d     # duplicate declaration in one file (E0428)
```

A duplicate declaration survives every file-existence check, because both
`pub mod Build;` lines resolve to a real `Build.rs`. Only the compiler and this
`awk` see it.

## The embedded-asset depth trap

`include_str!` / `include_bytes!` are relative to the *source file*, so every
relocation that changes a module's depth silently breaks them, and the error
names a path that is one `../` too long or too short. Do not "fix" the depth:
that encodes the property the migration just changed and the next move breaks it
again. Address from the crate root instead:

```rust
include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Source/<Dir>/<name>.md"))
```

Before touching them, prove the assets still exist and their bytes are unchanged
(`git diff --stat <baseline> -- <asset dir>` prints nothing). If the bytes moved,
the failure is content loss wearing a path bug's clothes and the card is a
restoration, not a repoint.

## Programme shape

One linear chain, highest priority first, so only the head is ever `ready`:

1. **Repair cards**, one per error family, each owning a disjoint file list and
   gated on a *text probe* of its own class
   (`cargo check … | grep -cE 'E0255|E0428|E0432'` prints `0`). A repair card may
   run the compiler as a diagnostic and must report the count for its own class
   before and after; it must not chase errors outside its class.
2. **One build card**, gated on every repair card, that owns the full gate
   matrix - including the legs that have never run because the first gate failed
   first (`clippy`, `fmt --check`, the runtime FFI tests). Expect a large tail
   there; a tree that has never been clippy-clean is not a tree with a few
   warnings.
3. **One equivalence card**, gated on the build card, that proves behaviour
   survived (below).
4. **Improvement cards**, gated on equivalence. Anything the person asked for
   beyond repair belongs here, never mixed into the repair wave: a repair card
   that also renames a family cannot be verified, because two variables moved.

A repair card's acceptance is a count, and counts are the weakest criterion -
pair each with a probe naming the forbidden construct (`grep -rn 'as Other'`
must print nothing) so the card cannot pass by hiding what it removed.

## Running the build gate

The build card is where the tree first meets `clippy`, `fmt --check` and the
runtime FFI tests, so expect a tail, not a warning list. Order the work so the
multi-minute compile is never on the critical path:

1. Launch `cargo check --workspace --release` in the background
   (`terminal(background=true, notify=true)`), then take the cheap gates that do
   not need it while it runs: `cargo fmt --all -- --check`, the static FFI
   checker, the CI-mirror parity script.
2. Fix the compile tail one error class at a time and re-run the check after
   each batch - `cargo check` aborts at the first crate that fails, so a
   green-to-red swing is normal until the last class is gone.
3. Run `cargo clippy` WITHOUT `-D warnings` (and with `--all-targets`) first:
   `-D warnings` turns the first warning into an error and hides the rest, while
   a plain pass lists the whole set in one run. Fix, then run the canonical
   `cargo clippy … -- -D warnings` gate.
4. `cargo test` also stops at the first failing test TARGET. Each run reveals
   one target's failures; fix and re-run the whole suite rather than guessing
   which target fails next.
5. Re-run every canonical gate bare on the final tree - any result from before a
   later gate reformatted or edited files is stale.

Capture exit codes by redirecting, never through a pipe:

```sh
cargo check --workspace --release > .hermes/tmp/check.log 2>&1
echo "EXIT:$?" >> .hermes/tmp/check.log
```

`${PIPESTATUS[0]}` is bash-only; on zsh (the macOS default) it expands empty and
the run records no status. Pipe once to read a long log if you must, then re-run
the canonical command on its own.

`cargo clippy` without `--all-targets` does not compile `cfg(test)` modules, so
warnings living in `Source/**/Test*.rs` are invisible to the CI gate yet still
break `cargo test` when they are errors. Triage by target: an `E0423` in a test
module is a test-gate failure, not a clippy one.

### Harness defects a relocation surfaces

Three classes account for almost every test failure on a freshly relocated
tree, and none of them is a behaviour change:

- **A fixture path that names a deleted `mod.rs`.** A test embedding
  `concat!(env!("CARGO_MANIFEST_DIR"), "/Source/X/mod.rs")` points at a file the
  migration removed. Repoint it to the surviving atomic file (`Source/X.rs`);
  grep `mod\.rs` across `Source/**/Test*.rs`, `tests/` and `examples/` after any
  wave that deletes `mod.rs` files.
- **A guard that parses the OLD embedded-asset address form.** A packaging test
  that extracts `include_str!("literal")` finds zero targets once the address
  becomes `concat!(env!("CARGO_MANIFEST_DIR"), …)`. When you change the
  addressing form, grep the tests for the form you replaced; repair the parser
  to key on the stable tail (the asset directory), so both forms resolve.
- **An absolute-zero assertion on a process-global cumulative counter.** A test
  that reads a metrics snapshot and asserts `0` passed in a smaller suite and
  fails once more test modules share the binary, because any parallel test that
  bumps the counter first poisons it. A single green run proves nothing - run
  the target three times, since the failure is order-dependent. The precondition
  (a fresh process) cannot be re-established in-process, so
  `#[ignore = "<reason>"]` is the honest repair; keep the test identifier, and
  check sibling assertions on the same globals for the latent race.

## Proving behavioural equivalence against the baseline

A green build proves the tree compiles; it does not prove the migration
preserved behaviour. Measure against the last tree that actually ran, without
disturbing the working tree:

```sh
git worktree add --detach /tmp/<name>-baseline <baseline-sha>
```

Then compare, cheapest sharpest signal first:

```sh
# test-name sets - the sharpest signal, because a renamed fn silently
# disappears from discovery and the suite still reports green
cargo test --workspace --release -- --list 2>/dev/null | grep ': test$' \
  | sed 's/: test$//' | sort -u > /tmp/head.tests
(cd /tmp/<name>-baseline && cargo test --workspace --release -- --list 2>/dev/null \
  | grep ': test$' | sed 's/: test$//' | sort -u) > /tmp/base.tests
comm -23 /tmp/base.tests /tmp/head.tests    # must print nothing

# exported symbol set
nm -gU <dylib> | awk '{print $NF}' | grep '^<prefix>_' | sort -u > /tmp/head.syms
diff /tmp/base.syms /tmp/head.syms          # must print nothing
```

State the dylib path you measured: `Target/release/` and
`Target/<triple>/release/` are both possible and a diff against the wrong one
reads as total symbol loss.

Add the wire-format round trip (render then parse, fixture bytes identical) and
the generated-bindings check. A difference is a **finding**, not a test to
update: repair it only when it is a discovery or plumbing loss (a missing
declaration that dropped a test file, a `cfg` that no longer reaches the test
target). Editing the test to match new behaviour destroys the only evidence you
have.

Remove the worktree before closing (`git worktree remove`) and assert it is gone
- a stale detached worktree holds a `Target/` and confuses the next baseline
measurement.

## Pitfalls

- **A static FFI checker passing is not the dylib building.** It parses symbols;
it does not compile. A wave can report "static FFI contract: passed" while
`cargo check` fails with 49 errors. Never cite it as build evidence.
- **Never resolve a collision by renaming the module.** The module name is the
address; renaming it moves every consumer to buy one alias.
- **A duplicate `pub mod` is invisible to every resolver.** File-existence
checks accept both lines. Only the compiler or a per-file `uniq -d` catches it.
- **`grep` returning nothing is the PASS condition for a stale-path sweep,** so
read exit `1` as clean, `0` as a hit, `2` as a real error. Never invert them.
- **Do not fold improvements into repair cards.** The repair wave's whole value
is that its verdict is unambiguous; a card that also restructures cannot be
verified by a count.
- **An external audit is a hypothesis per row.** Confirm each named site in the
source before briefing it, and adjudicate its *proposals* against the taxonomy's
own diagnostic - an audit can praise the anti-pattern and propose transposing
the one family that is already correct.
- **A `git grep` pathspec with `*` does not cross `/`.** `-- 'crates/*/Source/ABI'`
matches no file and reports a symbol count of zero; pass each crate path
explicitly (`-- crates/a/Source/ABI crates/b/Source/ABI`). Compare symbol SETS
(`grep -o 'fn <prefix>_[A-Za-z_]*' | sort -u`), not diff lines: a body that a
formatter pulled onto one line is not an identifier change, and a line-level
diff will show it as one.
