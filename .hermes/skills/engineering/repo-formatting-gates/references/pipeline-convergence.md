# Proving a format pipeline converges

A formatter pipeline converges when running it on an already-formatted tree
reports **zero** changes. Without that property, "changed N files" carries no
information: a real diff and pure churn look identical, and every run rewrites
the tree.

## The test (three commands, no ambiguity)

```sh
python3 Maintain/Format/Rust.py --All          # pass 1
python3 Maintain/Format/Rust.py --All          # pass 2: must be 0
<the real formatter>                            # rustfmt / prettier --write
python3 Maintain/Format/Rust.py --All          # pass 3: 0 = converges
```

Pass 2 proves the pass is idempotent **with itself**; pass 3 proves it is
compatible **with the formatter**. A pass that is 0 on pass 2 and non-zero on
pass 3 is oscillating: the formatter undoes it, and the next run redoes it.

## Measured failure shape

A blank-line inserter (blank line after `;` `}` `,` `{`) ahead of rustfmt:

```
pass 1            changed 1920/2314
pass 2            changed    0/2314   <- idempotent alone
rustfmt (30s)
pass 3            changed 1920/2314   <- rustfmt undid all of it
```

The same shape in TypeScript: `TypeScript.py` -> `prettier --write` ->
`TypeScript.py` reports `would change 1/1` again. Result: 1,920 Rust files and
489 TS files rewritten on every run, roughly doubling wall time while producing
no new formatting.

## Variant: insert-then-normalise is a legitimate design

The owner of this pipeline stated the intent explicitly: the blank-line pass
"inserts newlines everywhere, and then lets rustfmt re-format them properly; if
that's done, leave as is". Under that design the tree does **not** converge by
the test above and does not need to - rustfmt's output is the intended end
state, and a second run rewriting 1,900 files is the cycle working, not drift.

Do not "fix" it by deleting the pre-pass. What the design does require:

1. **The normalise step must run LAST and must SUCCEED on every file.** The
   only real failure mode of insert-then-normalise is a normalise step that
   silently skips files, leaving the inserted text as final output
   (`formatter-write-refusals.md`).
2. **The normalise step's stderr is load-bearing** - never `2>/dev/null` it.
3. **Verify the end state, not the delta.** `cargo +nightly fmt --all -- --check`
   reporting 0 diffs, and 0 write refusals in the pass log, are the evidence.
   `changed N` is expected and meaningless here.

## Why these two fight

- rustfmt strips a blank line immediately after `{` (start of block) and
  reformats macro bodies (`format_macro_bodies`), removing blank lines the
  inserter just added after `,`.
- Prettier normalises blank lines inside blocks and object literals the same
  way.

Disabling only the brace rule was measured: 1,920 -> 1,264 files. Partial
mitigation is not convergence.

## Rules that follow

1. **One authority per file type.** A cosmetic pre-pass may only emit what the
   real formatter preserves; otherwise it is a generator of churn.
2. **Decide the authority before touching the pipeline.** Either the real
   formatter is the final authority (then a cosmetic pre-pass may only emit what
   it preserves, or the design is insert-then-normalise and churn is accepted -
   see the variant above), or the cosmetic pass is (then the real formatter must
   not run after it). Keeping both without deciding produces churn nobody owns.
3. **Report work separately from churn.** Run the pass twice before quoting a
   number; "changed 1,920" on the second run means the pipeline is broken, not
   that the tree needed work.
4. **A slow run is not automatically a slow tool.** Profile per pass first (see
   `tree-walk-and-scan-cost.md`); the churn above cost more wall time than the
   tree walk did.
