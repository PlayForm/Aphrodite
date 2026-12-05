# Which config a formatter actually reads

When a formatter's output disagrees with the config you edited, the first
question is not "what does the config say" but "which file did it load".

## Get the effective config, do not infer it

```sh
rustup run nightly rustfmt --print-config current <a-file-in-the-tree>
prettier --find-config-path <a-file-in-the-tree>
```

Run it from the directory the build runs in. If the printed `max_width`,
`fn_call_width` or `parser` differs from the file you edited, you edited a file
nothing reads.

## rustfmt: auto-discovery re-validates width keys on every module pass

`cargo fmt` invokes `rustfmt --edition <E> <files...>` with **no
`--config-path`**; rustfmt discovers `rustfmt.toml` by walking up from the
working directory. On that discovery path it re-checks the width keys once per
module-tree pass and floods stderr with:

```
`fn_call_width` cannot have a value that exceeds `max_width`.
`fn_call_width` will be set to the same value as `max_width`
```

Facts established by measurement (they are counter-intuitive):

- The warning appears even when the value **equals** `max_width` (79 with
  `max_width = 80` still warns on multi-file runs).
- It appears only on **multi-file / module-tree** invocations. The same config
  with a single file is silent - that asymmetry is the tell.
- Passing `--config-path rustfmt.toml` to `cargo fmt` after `--` does **not**
  suppress it; cargo still resolves the file itself.
- Deleting the keys is not neutral: with `use_small_heuristics = "Default"` the
  widths fall to fractions of `max_width` (e.g. `fn_call_width` 60), and with
  `"Off"` they become unlimited. Either way the whole tree reflows.

**Fix:** keep the keys at the ceiling the repo wants, and filter exactly that
one phrase at the call site so real failures still print:

```sh
RustLog="${TMPDIR:-/tmp}/rustfmt.log"
\cargo +nightly fmt 2> "$RustLog" ||
	\echo "Warning: cargo +nightly fmt failed - continuing."
\grep -v 'cannot have a value that exceeds' "$RustLog" >&2 || :
```

`use_small_heuristics = "Max"` does not trigger the warning path at all - a
repo that only needs "everything may use the full width" can use `Max` and drop
the explicit keys.

## Prettier: `parser: "babel-ts"` rejects valid TypeScript

A config that forces the Babel parser on `.ts` fails on files that TypeScript
and esbuild both accept:

```
[error] File.ts: SyntaxError: Unexpected token (1929:16)
```

The reported position is misleading - it points at an innocent token several
statements after the construct Babel cannot parse. Settle it by running the same
file through both parsers:

```sh
node node_modules/prettier/bin/prettier.cjs --check --parser typescript <file>
node node_modules/prettier/bin/prettier.cjs --check --parser babel-ts   <file>
```

`typescript` is Prettier's own default for `.ts`/`.tsx`; the `babel-ts`
override is a downgrade that buys nothing. Change the override to `typescript`
and re-check the tree - the parse-error count should go to 0 while ordinary
"code style issues" remain.

A fleet sweep is worth it once one config is found: every copied
`prettier.config.*` carries the same override.

```sh
grep -rl 'parser: "babel-ts"' --include='prettier.config.*' ~/Developer
```

Verify each edit parses as JavaScript (`node --check <config>`) and probe one
real source file per repo - a config that loads is not proof it formats.
