# Tree-walk and scan cost in whole-tree format passes

A format run that takes minutes with high `sys` time is usually not formatting.
It is walking. Diagnose before optimising anything else.

## The defect: `-not -path` filters output, it does not stop descent

```sh
# WRONG for a big tree: find still enters every excluded directory, then
# discards the entries. Every excluded vendored tree is traversed in full.
find . -type f -not -path "*/node_modules/*" -not -path "*/Dependency/*" | ...
```

`find` descends into `node_modules/`, `Dependency/`, `Target/`, `.git/` and
then throws the results away. With ~20 `-not -path` patterns, every one of
hundreds of thousands of entries is also tested against all of them.

Measured on a monorepo with vendored trees:

| walk | entries visited | time |
|---|---:|---:|
| `-not -path` (filter only) | 587,852 | 113.9s |
| `-prune` (stops descent) | 86,230 | 5.6s |

Five passes each paying the filter-only walk is ~570s of a ~740s run. The same
fix turned a 290s shell pass into 6s and a 139s line-ending pass into 59s.

## Measure it in two commands

```sh
/usr/bin/time -p sh -c 'find . -type f -not -path "*/node_modules/*" | wc -l'
/usr/bin/time -p sh -c 'find . -name node_modules -prune -o -type f -print | wc -l'
```

The entry-count ratio is the amount of work being thrown away.

## Prune predicate, shared by every pass

Define it once and reuse it; five copies of an exclusion list drift apart.

```sh
Prune() {
	\printf '%s\n' \
		-type d -path '*/Dependency/*/Dependency/?*' -o \
		-name node_modules -o \
		-name .git -o \
		-name Target -o \
		-name target
}

find . \( $(Prune) \) -prune -o -type f -name '*.sh' -print0 |
	xargs -0 -n 50 -P "$Parallel" shfmt -w
```

`-prune` on a matched entry stops descent; the `-o -type f ... -print` branch is
the payload.

## Trap: a trailing `*` in `-path` matches EMPTY

`-path '*/A/*/B/*'` also matches `.../A/x/B` itself, because the final `*` may
match zero characters. Pruning on that pattern removes the **container**, so
files sitting directly in it (a wrapper README) silently vanish from the run.

Use a directory-only, non-empty match:

```sh
-type d -path '*/Dependency/*/Dependency/?*'
```

Verify both directions, never just one:

```sh
find . \( $(Prune) \) -prune -o -type f -name 'README.md' -print \
  | grep -c '^./Dependency/Tauri/Dependency/README\.md$'      # want 1
find . \( $(Prune) \) -prune -o -type f -name 'README.md' -print \
  | grep -c '^./Dependency/Tauri/Dependency/Editor/'          # want 0
```

## Wrapper files vs vendored forks

"Never reformat vendored code" is not "exclude the vendored root". In a
`Dependency/<Owner>/Dependency/<Fork>/` layout the wrapper levels
(`Dependency/README.md`, `Dependency/<Owner>/README.md`,
`Dependency/<Owner>/Dependency/README.md`) are owned by this repo and ARE
formatted; only the fork subtrees are vendored. A predicate that prunes the
whole `Dependency` tree silently drops them - prune the fork level only.

The same rule has to be encoded in every consumer of the walk: the shell prune
predicate, the markdown formatter's own `ShouldProcess` (check the depth below
the fork container, not merely the presence of two `Dependency` segments), and
`.prettierignore`. Verify each with a real path, not by reading the pattern.

## Batch and parallelise the payload

- `xargs -I {} cmd` spawns one process per file. For a 2,300-file Rust tree that
  is 2,300 formatter startups. Use `xargs -0 -n 25 -P "$Parallel" cmd` instead.
- Resolve the binary once outside the loop. `rustup run nightly rustfmt` per file
  pays the rustup proxy on top of the formatter: `Rustfmt=$(rustup which
  --toolchain nightly rustfmt)` and call `"$Rustfmt"`.
- Derive the core count portably:
  `Parallel=$( (command -v nproc >/dev/null 2>&1 && nproc) || sysctl -n hw.ncpu )`.
- `xargs` exits 123 when any invocation fails; under `set -e` that aborts the
  pass. End the pipeline with `|| :`, not `|| \true` (see the shell skill for
  why `\true` is unsafe).

## Is a Rust `find` replacement worth it?

A walkdir-based runner (`prun`-style: `-R root -F -P -E '<globs>' -C '<cmd>'`)
prunes during the walk and is fast:

| approach | time on 2,321 `.rs` files |
|---|---:|
| filter-only `find` | ~114s |
| pruned `find` + `xargs` | 5.0s |
| walkdir runner with `-E` | 2.0s |

Two caveats decide it: its **default exclude set rarely matches the repo** (a
vendored tree it does not know about costs 8x: 16.7s vs 2.0s), and it runs **one
command per matched file**, with no batch/arity flag - so it loses to
`xargs -n` for formatters that accept many paths. Use it where per-file
execution is the natural shape; keep batched `find | xargs` otherwise.
