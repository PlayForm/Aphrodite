---
name: repo-formatting-gates
description: "Use when running a repo's format gates with CI parity."
version: 1.5.0
author: Hermes Agent
license: MIT
platforms: [linux, macos]
category: engineering
category_taxonomy: engineering/repo-formatting-gates
date: 2026-09-25
metadata:
    hermes:
        tags:
            [engineering, formatting, gate-checking, toolchain-pinning, scoping]
        related_skills: [code-quality-improvement, markdown-readme-audit-fix]
status: active
---

# Repo formatting gates

## When to Use

Load before running, changing or repairing any repo's formatter: a `--check`
gate, a format config change (line width, tabs vs spaces, a new formatter), a
red format gate in CI, or a write pass over the tree. Also load when the ask is
"format everything with <style>" - the style lives in more than one config file.

Run and repair a repo's formatting gates the way CI actually enforces them. The
cardinal rule: the gate that counts is the one CI runs, with CI's TOOLCHAIN and
CI's SCOPE - never the formatter that happens to be on PATH and never a
root-wide sweep the CI gate does not make.

A formatter plugin must have a surface. Census the repo's file types before
installing one (`git ls-files | sed 's/.*\.//' | sort | uniq -c`): a plugin
declared in `plugins` but absent from `node_modules` aborts the entire run, and
a plugin with no matching file never runs at all. Record the rejected plugins
and the reason in the config header.

## Map

- `references/width-and-indent-change.md` - where width and indent style are
  declared, what must move together, what "tabs everywhere" cannot mean, and how
  to run and verify a whole-tree reformat.
- `references/prettier-plugin-aggregation.md` - how to inventory the Prettier
  plugins used across `~/Developer`, which config is the house base, how to scan
  a fleet tree without hanging, and why a plugin with no matching file type is
  never installed.

## Procedure

1. **Read the CI gate first.** Find the workflow step that runs each formatter
   (Check.yml / push workflows): the exact command, the toolchain (a pinned
   `cargo +nightly-<pin> fmt --check`, or an UNPINNED `toolchain: nightly` that
   resolves to whatever is latest when the run starts), and the SCOPE
   (`astral-sh/ruff-action` with `src: plugins/...` - a scoped ruff never sees
   the rest of the tree). The gate is whatever that step runs.
2. **Check the toolchain pin** (`rust-toolchain.toml`) against the CI's
   formatter pin. If the rustfmt.toml has nightly-only options and the toolchain
   file pins STABLE, plain `cargo fmt` is NOT the gate formatter.
3. **Run each gate with CI parity**: `cargo +<ci-pin> fmt --check` for rust, the
   CI-scoped ruff command, `npx prettier --check` on the tracked md set. For a
   local ruff pass, scope to the repo's own tracked files:
   `ruff format $(git ls-files '*.py')` - `git ls-files` never lists submodule
   contents, so vendored trees are excluded automatically.
4. **When a gate is red, decide if the product changed or the TOOL changed.** A
   newly-flagged set with no matching source edits usually means the tool
   version moved (new ruff formats Python inside .md, new rustfmt reflows) -
   compare against what the CI scope actually covers before touching files.

## Lint gates beside the formatter

A formatter gate and a lint gate fail differently, and the lint gate's own
output lies about its size.

- **A failing diagnostic count is truncated, never the size of the debt.**
  `cargo` aborts the remaining targets once the first one fails, so a run that
  stops in one crate's lib test never reaches its bins, examples, integration
  tests, benches or the other workspace crates. Fix the visible batch, re-run,
  and expect the next batch; scope a card, an estimate or a claim from the FINAL
  count, never from the first one.
- **Cargo caches lint verdicts per target.** After edits, a re-run that prints
  only `Finished` can be reporting cached results for targets you never
  re-linted. Force the package's whole target set with
  `cargo clean -p <crate> [-p <crate>]` and re-run the gate; that is the
  evidence a green verdict covers every target rather than the one that changed.
- **`--all-targets` on the WORKSPACE is the gate; `-p <crate>` is not a
  substitute.** A package-scoped run can also resolve features differently from
  the workspace run and pull dependencies the workspace build never needed.
  Verify with the exact command CI runs.
- **A style lint that contradicts the repo's documented house style is switched
  off crate-wide in the crate root, with a rationale comment - never per-site
  `#[allow]` and never by renaming the code to satisfy it.** Crate-root inner
  attributes do not reach `examples/`, `tests/` or `benches/`: each is its own
  crate, so it needs the same block. `#[expect(lint)]` is not a workaround when
  the lint fires in some targets and not others -
  `unfulfilled_lint_expectations` turns the expectation into an error under
  `-D warnings`; make the value actually read (destructure it) instead.

## Pitfalls

- **A formatter config full of nightly-only options silently diverges under the
  STABLE toolchain.** When rustfmt.toml sets `unstable_features = true` plus
  nightly-only keys (`imports_granularity`, `group_imports`,
  `format_code_in_doc_comments`, `ignore`, `space_after_colon`...), STABLE
  rustfmt silently ignores them (warnings: "unstable features are only available
  in nightly channel") and emits different output (spaces after colons, flat
  imports). Format with the gate-equal formatter `cargo +<ci-pin> fmt`; a STABLE
  pass can flip a green gate red by re-introducing exactly the divergence the
  nightly rules remove.
- **VSCode Alt+F is a third formatter - wire it to the same pin.** rust-analyzer
  uses whatever `rustfmt` it resolves; a repo with a nightly-only config needs
  `rust-analyzer.rustfmt.overrideCommand: ["rustup", "run", "<pin>", "rustfmt"]`
  in .vscode/settings.json or editor formatting diverges from CI. Check for the
  existing override before touching the formatter.
- **Never reformat vendored submodule content - and a glob does not respect your
  intent.** A root-wide pass walks `vendor/` or `Module/` (submodule checkouts
  live in the working tree; the parent's VCS ignore file says nothing about
  them). Reformatting them dirties submodules and rewrites upstream docs. Two
  mechanisms let it happen even when `.prettierignore` names the tree: a write
  target passed as a GLOB (`prettier --write "**/*.sh"`) is expanded by prettier
  itself, and a per-owner ignore list (`Module/<owner>/` once per submodule)
  silently stops covering an owner that a later pin added. The tell is
  `[error] No parser could be inferred for file <vendored script>` with exit
  code 2 - prettier reached a file you believed was excluded. Build the write
  list with `find` instead and keep ONE blanket directory entry, so neither the
  glob nor the ignore file has to be trusted alone:

    ```sh
    find . -path ./Module -prune -o -type f -name "*.sh" \
    	-not -path "./node_modules/*" -exec ./node_modules/.bin/prettier --write {} +
    ```

    Settle "is this file actually ignored?" with `prettier --file-info <path>`
    (`"ignored": true`), never by reading the ignore file - and prefer
    `find`+`-exec ... {} +` over `| xargs`, which runs the formatter once with
    no arguments on an empty file set.

- **A shell guard may refuse to execute a `node_modules/.bin/*` shim.** When
  that happens the formatter is not broken and the gate script is not wrong:
  invoke the CLI entry directly
  (`node node_modules/prettier/bin/prettier.cjs --check .`) to get the verdict,
  and leave the script calling the local binary, which is what a normal shell
  and CI run.
- **Latest ruff formats Python blocks inside .md files** - a
  `ruff format --check .` at the repo root flags doc/note files (and vendored
  wikis) that the CI's scoped ruff never checks. This is a tool-version change,
  not a repo regression: verify the CI scope before "fixing" the flagged files,
  and leave the .md python blocks to prettier (the markdown owner).
- **The nightly-vs-stable warning lines are the tell.** Stable rustfmt prints
  "can't set X, unstable features are only available in nightly channel" for
  each ignored option - if you see them, the pass you just ran is NOT the gate
  formatter and its output is not gate-clean.
- **An UNPINNED `toolchain: nightly` in CI resolves at RUN TIME - a local dated
  nightly goes stale.** CI diffs that reformat code you did not touch while
  local `fmt --check` is green mean the CI formatter is NEWER than the local
  one, not that the tree drifted. Typical tell: newer rustfmt reflows
  `&&`-chained let-chain conditions so every operand sits on its own line
  (`&& w == 0 && let Some(..)` becomes `&& w == 0` / `&& let Some(..)`), while
  the older formatter accepts the merged shape. Fix: `rustup update nightly` to
  sync the local formatter to the CI-resolved one, apply exactly the shape the
  CI diff shows (manual edit, not a formatter run from the stale toolchain), and
  re-run `cargo fmt --all -- --check` under the fresh formatter. Never "repair"
  the diff list with the stale formatter - a stable/dated pass can re-introduce
  the divergence the newer rules remove.
- **One workflow can carry TWO toolchain pins - grep the WHOLE file, not just
  the main setup step.** A Check.yml may have a repo-wide `toolchain: nightly`
  setup AND a separate "fmt only" step with its own dated pin
  (`cargo +nightly-2026-05-01 fmt --check`). The dated step is the real fmt
  gate; the main setup is irrelevant to it. When the repo moves to latest
  nightly, remove BOTH the dated step and its `+nightly-<pin>` command - leaving
  one resurrects the old formatter's output expectations and the gate flips red
  on the exact files the new nightly reformatted.
  `grep -n 'toolchain:\|+nightly' .github/workflows/*.yml` shows every pin; zero
  dated pins must remain.
- **Workflow files are branch-owned identity - a toolchain fix on Development
  does NOT reach Current.** When a repo runs two branches (Development + release
  Current), a CI/format fix committed on one branch silently fails on the other:
  the release branch's Check.yml still has the dated pin and its fmt gate flags
  the whole tree. After any workflow/toolchain change, verify the equivalent
  file on BOTH branches
  (`git -C <release-worktree> diff HEAD Development -- .github/workflows/`) and
  port the fix across before declaring the gate green for the release line.
- **A stable pass reporting HUNDREDS of diffs is a tool divergence, not a repair
  signal.** `cargo fmt --check` under stable against a nightly-config repo
  reports the whole tree as unformatted (e.g. 684 hunks, 112 in your new tree)
  while the CI-pinned command reports 0-1. Do NOT start "fixing" files on the
  stable diff list - run the CI-pinned command first; the count collapses. Then
  fix only what the pinned command flags (usually one file the sweep got wrong).
- **Re-verify after anything rewrites the tree between check and report.** An
  external auto-committer/sweeper can reformat files (often with a DIFFERENT
  toolchain than the gate - a stable sweep re-introduces exactly the divergence
  nightly removes, e.g. `: &T` spaces where `space_after_colon = false` wants
  `:&T`) between your `fmt --check` and your summary, so a check run minutes
  earlier is stale. If the diff list changes across runs, or files you never
  touched appear in it, or `git status` shows edits that vanish on re-read:
  re-run the CI-pinned command after the sweep settles, and grep the diff list
  for YOUR tree before claiming your files are clean or dirty.
- **Decide whether a format failure is YOURS before reformatting a shared
  file.** On a tree that already carries other workers' dirty files, run the
  formatter against the committed version
  (`git show HEAD:<file> | <formatter> --stdin-filepath <file> --check` - stdin
  form resolves the repo's config and plugins from the real path and leaves no
  scratch file; a `git show HEAD:<file> > <scratch>` copy at a foreign path
  needs the config passed explicitly or its verdict is not comparable) and diff
  the formatter's own output against the working file
  (`<formatter> <file> > <scratch2>; diff -u <file> <scratch2>`): if no hunk
  touches the lines you added, the failure belongs to someone else's prose.
  Never `--write` that file to make your own gate green - it rewrites their
  paragraphs into your diff and buries your change. Report the pre-existing
  failure with that evidence and leave the file to its owner; a write pass over
  a shared file is a merge conflict you authored.
- **A pnpm-workspace.yaml ABOVE the repo hijacks `pnpm exec` / `pnpm install`
  from inside it.** Repos living under a parent workspace root that carries its
  own pnpm-workspace.yaml resolve upward: `pnpm exec prettier` runs the parent
  project's lifecycle scripts (a foreign postinstall can fail the whole run) and
  `pnpm install` re-resolves the workspace. Run the repo's LOCAL binary directly
  (`./node_modules/.bin/prettier`) or install with
  `pnpm install --ignore-workspace --no-lockfile`; the VS Code prettier
  extension likewise resolves plugins from the ambient workspace - harmless when
  versions match, but verify with the local binary, never the editor log. When
  the repo itself IS the workspace root, `pnpm add -D` refuses with
  `ERR_PNPM_ADDING_TO_ROOT` - pass `-w` (`pnpm add -w -D <pkg>`), then prove the
  new plugin resolves with one local `prettier --check .`.
- **A gate verdict must come from the formatter's own exit code, never
  `cmd | tail -N && echo PASS`.** The `&&` binds to `tail`'s exit code (always
  0), so a failing formatter piped through `tail` reports a false PASS - the
  classic "fmt: CLEAN" on a red gate. Capture the real status by redirecting and
  echoing `$?` after the command (`fmt --check > log 2>&1; echo "EXIT:$?"`); run
  it unpiped and let the harness truncate the output. Do NOT reach for
  `${PIPESTATUS[0]}` as the portable fix: it is bash-only and expands EMPTY in
  zsh (the macOS default shell, where the array is `$pipestatus`, 1-indexed), so
  a script relying on it records no status at all and reads as a pass. A
  `{PENDING}` release-note gate row filled from such a run is a false release
  claim.
- **Never run a write pass while a build is in flight.** `cargo fmt --all`
  rewrites sources in place; running it while `cargo check`/`test`/`clippy` is
  compiling makes the compiler read files mid-rewrite and can fail or rebuild on
  mtimes. Sequence the order: long compile in the background, `--check` gates
  meanwhile, and the write pass only after the build returns - then re-run the
  canonical `--check` and any gate that compiled the tree.
- **Generated artifacts must be formatter-canonical BY CONSTRUCTION, and the
  formatter runs AFTER generation (user preference).** A hand-rolled exporter
  that emits tab-indented YAML fails prettier's parser outright ("Tabs are not
  allowed as indentation") - fix the emitter to produce canonical output, do not
  paper over the artifact with a `.prettierignore` entry. Generation scripts
  that produce docs/fixtures end with the format pass (cargo fmt + prettier
  --write) and then the full test suite, so a refresh leaves the tree gate-clean
  with zero manual follow-up; a stable `prettier --write` on generated files
  then only pads tables and is reproducible output.
- **A width or indent preference lives in EVERY formatter config - changing one
  leaves the repo split.** `max_width` (rustfmt) and `printWidth` (prettier) are
  separate declarations with separate owners, and `.editorconfig` mirrors the
  indent style for editors. Move them in one commit and update the comment that
  quotes the old number; a lone change means half the tree wraps at the old
  width and re-diffs on every later pass.
- **"Tabs everywhere" stops at YAML and TOML.** Those grammars reject tab
  indentation, so the prettier overrides that keep `*.{yml,yaml}`, `*.json` and
  `*.toml` on two spaces are load-bearing, not leftovers - removing one makes
  the parser fail with `Tabs are not allowed as indentation`. Say so when the
  request is "tabs everywhere" instead of flattening the override.
- **Markdown that "is not formatted" is usually `proseWrap: "preserve"`.** With
  `preserve`, Prettier only normalises tables and lists and leaves long prose
  lines exactly as authored, so a saved file looks untouched. Set
  `proseWrap: "always"` (the shared `~/Developer` base does) so prose reflows to
  `printWidth` - that is what makes `.hermes/**/*.md` visibly formatted. The
  repo config is `prettier.config.mjs`, not `.prettierrc`; the shared base lives
  at `Application/NikolaRHristov/DotFile/.config/base/prettier.config.mjs`.
