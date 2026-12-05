# Why a formatter silently skipped files

A formatter that cannot parse or resolve a file does not fail loudly: it prints
an error, skips the write, and exits. Anything that discards that stderr turns
the skip into "the file is already formatted".

## Never discard a formatter's stderr

```sh
# WRONG: the error is the only evidence the file was not written
find . -name '*.rs' -print0 | xargs -0 rustfmt 2>/dev/null || :

# RIGHT: keep real errors, drop only known-noisy notices
find . -name '*.rs' -print0 |
	xargs -0 -n 25 -P "$Parallel" "$Rustfmt" --config-path rustfmt.toml \
		2> "$Log" || :
\grep -v 'cannot have a value that exceeds' "$Log" >&2 || :
```

Batching makes the silent skip worse: `xargs -n 25` reports one failure for a
batch, so you cannot tell which of the 25 files was skipped. The stderr line
names the file - keep it.

## rustfmt: refuses to write when a `mod` cannot resolve

```
Error writing files: failed to resolve mod `StartAuth`: cannot parse .../StartAuth.rs
```

rustfmt follows `mod` declarations, so one unparsable module poisons its
parents. The parent file is left exactly as the pre-pass left it. In an
insert-then-normalise pipeline that means the *inserted* text is the final
output - the shape a reader sees as "the formatter is broken".

## The defect class behind most refusals: doc comments in illegal positions

`//!` is an INNER doc comment: it may only appear before any item. `///` is an
OUTER doc comment: it IS an item's doc, so anything after it is no longer "at
the top".

```rust
//! # Module            // legal
//! docs
/// - bullet            // WRONG: this is an item doc
//! more module docs    // now illegal -> E0753 expected outer doc comment
```

Two illegal shapes, both fatal to the whole file:

| shape | fix |
|---|---|
| `///` inside a leading `//!` block, with `//!` still below it | convert those `///` to `//!` |
| `//!` anywhere after the first item (a stray mid-file doc block) | convert to `//` |

A third variant is a doc comment attached to nothing - `///` before a `}` or a
blank line, usually the symptom of a preceding syntax error such as a struct
field missing its trailing comma (`E0585`).

## Detect it without false positives

A naive "`//!` after any non-comment line" scan flags every file whose header is
a multi-line `#![allow(...)]`, because the continuation lines (`non_snake_case,`,
`)]`) look like items. Track attribute bracket depth:

```python
seen_item, attr_depth = False, 0
for i, line in enumerate(lines):
	s = line.lstrip()
	if attr_depth > 0:
		attr_depth += s.count("[") - s.count("]")
		continue
	if s.startswith("#!") or s.startswith("#["):
		attr_depth = max(0, s.count("[") - s.count("]"))
		continue
	if s.startswith("//!"):
		if seen_item:
			print(f"{path}:{i+1}: illegal inner doc")
		continue
	if not s or s.startswith("//"):
		continue
	seen_item = True
```

For the leading-block case, only convert `///` lines that have a `//!` **below
them in the same block**; a `///` that ends the block legitimately documents the
first item.

## Verify a refusal is gone at the file, then the tree

```sh
rustfmt --config-path rustfmt.toml --check <file>   # must print no 'error'
<the full pass> 2> log || :; grep -c 'failed to resolve mod' log   # want 0
```

A zero count from the pass is the evidence; one green file is not, because the
parent of a broken module fails too.

## Other refusals found the same way

- **Orphaned block statements.** A deleted `#[test] fn name() {` header leaves
  `assert_eq!` calls at module level plus a stray `}`. rustc reports the stray
  `}` at EOF and points at the enclosing `mod` as "might not be properly closed".
- **A function-shaped macro.** `fn built_info!()` is not valid; a `macro_rules!`
  definition is. Generated files sometimes end with a batch marker comment
  (`// END BATCH 3`) next to such damage - remove the marker with the fix.
- **A missing trailing comma in a struct field list**, which turns the next
  field's doc comment into "a documentation comment that doesn't document
  anything" (`E0585`).
