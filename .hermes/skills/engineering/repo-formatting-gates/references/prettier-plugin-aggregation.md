# Aggregating formatter plugins across a local fleet

Answers: how to inventory the Prettier plugins used across `~/Developer`,
which config is the house base, how to scan a fleet tree that is too big for
`os.walk`, and why most of the inventory must NOT be installed.

## The house inventory (measured, not remembered)

- `~/Developer/prettier.config.mjs` is a two-line barrel that re-exports
  `Application/NikolaRHristov/DotFile/.config/base/prettier.config.mjs`. That
  file is the house base: `printWidth: 80`, `useTabs: true`, `tabWidth: 4`,
  `arrowParens: "always"`, `bracketSameLine`, `trailingComma: "all"`,
  `endOfLine: "lf"`, `quoteProps: "preserve"`, `proseWrap: "always"`, plus a
  plugin list, `tailwindConfig` and per-parser overrides. Read it before
  writing any new config - a repo config that disagrees with it is the outlier
  and needs a stated reason.
- `Application/CodeEditorLand/prettier.config.mjs` is the intense org-level
  form: comment-grouped sections (Core / Plugins / Organize attributes / Sort
  imports / File overrides), explicit plugin-order notes, `json-stringify` for
  `package.json`, and per-subdirectory Tailwind overrides. Copy its shape when
  a config must be self-documenting.
- Fleet usage, from 88 manifests: `prettier-plugin-toml` and
  `prettier-plugin-sh` in every tooling repo; `@ianvs/prettier-plugin-sort-imports`
  (11) rather than the `@trivago` or bare `sort-imports` forks;
  `prettier-plugin-packagejson` (9) rather than `prettier-plugin-pkg`;
  `prettier-plugin-astro` (35), `prettier-plugin-tailwindcss` (12),
  `prettier-plugin-organize-attributes` (8), and one-off
  `svelte`/`sql`/`java`/`kotlin`/`php`/`ruby`/`lua`/`autocorrect` installs.

## Install only what has a surface

Census the repo first:

```sh
cd <repo> && git ls-files | sed 's/.*\.//' | sort | uniq -c | sort -rn | head -30
```

Then install the plugins whose extension actually appears and reject the rest:
a plugin declared in `plugins` but absent from `node_modules` aborts the whole
run (`prettier` resolves the list before parsing any file), and a plugin with
no matching file never runs, so it is pure install cost and a peer-dependency
liability (Tailwind, Svelte and the language plugins need their compiler
installed to even load). A Rust + Markdown repo with no JS/TS source needs
`toml`, `sh`, `packagejson` and - if `.mjs` tooling configs exist -
`sort-imports`; nothing else.

Record the rejected plugins and the reason in the config header. That header is
the aggregation artifact: without it the next session re-runs the entire
survey to reach the same four names.

## Scanning the fleet without hanging

- `os.walk("~/Developer")` in `execute_code` exceeds the 300s cell limit: the
  tree carries dozens of repos plus `.git`, `target/`, `node_modules/`.
- A bare `rg` under `~/Developer` returns a fraction and no error - it honours
  `.gitignore` (including a fleet-wide `.gitignore.global`), so a 19-row
  "inventory" looks complete and is not.
- `rg --no-ignore` times out at 180s.
- Working method: a bounded `find` with prunes writing a file list to scratch,
  then parse that list in Python.

```sh
cd ~/Developer && find . -maxdepth 8 \
    \( -name node_modules -o -name .git -o -name target -o -name Module -o -name .venv \) -prune -o \
    -type f \( -name "prettier.config.*" -o -name ".prettierrc*" -o -name package.json \
              -o -name "biome.json*" \) -print \
    > "$SCRATCH/prettier-files.txt"
```

Parse with `json.load` per `package.json` for dependency keys containing
`prettier` (keep the version per repo - the fleet is not version-locked), and
regex the config files for their `plugins` arrays.

Prune scratch and fixture copies when counting: stale trees under
`.hermes/tmp/*` and `Fixture/**/Run/<hash>/` inflate a config census badly (56
"configs" of which ~20 were scratch copies of one file).

## After installing

`pnpm add -D` at a pnpm workspace root fails with `ERR_PNPM_ADDING_TO_ROOT`;
use `pnpm add -w -D <pkg>`. Then prove every declared plugin resolves by
running the local binary once - `./node_modules/.bin/prettier --check .` - and
read its exit code, not its prose: a plugin that cannot load aborts before
formatting, so a green check is the proof the list is honest.
