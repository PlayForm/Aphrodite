# Aphrodite - Development Context

Welcome! You're working on Aphrodite: a blazing-fast CCR compression engine
(Rust binary proxy + Hermes plugin) that turns large tool outputs into tiny
`<<<CCR:hash|type|size>>>` markers so agents keep full context at a fraction
of the token cost. Read this file first - it is the map.

## Current state (verified 2026-09-20)

- **Binary 1.5.0** - `crates/aphrodite` (plus `crates/aphrodite-hermes`,
  `package.json`, `plugins/aphrodite/BINARY_VERSION`). Live values:
  `aphrodite --version` / `aphrodite_stats` (hardcoded doc numbers drift).
- **Layout (ARRT target, migration not yet implemented)** - the existing
  directory-first Rust tree is migration input. Both crates retain
  `Source/Library.rs` and the binary `Source/Main.rs`. The canonical target is
  one independent definition per semantic file, kind-named exports, specific
  operation/relation before subject, and an atomic named file beside its child
  folder. Pure namespaces may be inline. Read `rust-source-taxonomy`,
  `aphrodite-source-relations` and `rust-module-resolution` before Rust layout
  edits; use `rust-semantic-migration` for a verified migration. Preserve ABI,
  package/target identity, wire contracts and existing consumer visibility.
- **Plugin 2.2.0** - `plugins/aphrodite` is a git submodule
  (PlayForm/Aphrodite-Hermes, remote `Source`). It is a **pure loader**: all
  compression/engine logic lives in the Rust dylib
  (`libaphrodite_hermes.dylib`); the FFI bindings are **generated**
  (`_bindings.py` via cbindgen → ctypesgen → finalize) and guarded by
  `test_finalize_bindings.py`.
- **Runtime home `~/.hermes/aphrodite/`** - `aphrodite.toml`, `binaries/`
  (binary + dylib, auto-downloaded/auto-updated), `directives/`,
  `hotreload/` (dylib hot-reloads on mtime), `ccr.db`. The layout
  self-heals on start (re-copies binaries/directives/hotreload).
- **Skills live dev-side** in `.hermes/skills/` (58 skills) and auto-load
  because the repo is listed in `skills.trusted_project_dirs`
  (`~/.hermes/config.yaml`).
- **Issue #11 preview machinery (landed in 1.4.6)** - honest previews: the
  `ok`-collapse is gone, the caller's type hint wins, build/error/linter/log
  arms surface real lines, `total_count` is real. `preview_max_chars` is
  wired end-to-end: env `APHRODITE_PREVIEW_MAX_CHARS` > TOML > default 120;
  absent key = unlimited. A broken/misleading preview is a bug, not cosmetic.
- **The ceremony** - Development builds, Current distributes (snapshot
  transplant, submodule first); the **B4 branch-identity audit gate (I11)**
  runs before ANY sync/tag (keyword-scan both refs for identity leaks);
  hotfixes work directly on Current and cherry-pick back with `-x`.
  `.githooks/` re-instated (2026-09-21) - parent-only hooks (post-commit,
  post-merge, post-checkout, pre-push) auto-commit submodule gitlink updates
  so pointers are never orphaned; they run only in the main parent
  (superproject guard) and only touch real mode-160000 gitlinks.
- **Two version tracks, never conflated**: binary 1.4.x vs plugin 2.1.x.
  `BINARY_VERSION` is a live distribution pointer - bumped LAST at tag time.

## Key paths

| What            | Where                                                                             |
| --------------- | --------------------------------------------------------------------------------- |
| Core engine     | `crates/aphrodite/Source/` (root `Library.rs`, one export per file)               |
| C ABI exports   | `crates/aphrodite/Source/ABI/` (one file per `aphrodite_*` export)                |
| Agent bridge    | `crates/aphrodite-hermes/Source/` (root `Library.rs`, `ABI/` exports)             |
| Plugin (loader) | `plugins/aphrodite/` (`plugin.yaml`, `BINARY_VERSION`)                            |
| Forked deps     | `vendor/headroom/` (submodule; `aphrodite-headroom-core`)                         |
| Config          | `aphrodite.toml.example` (tracked); `aphrodite.toml` (local, gitignored)          |
| Runtime         | `~/.hermes/aphrodite/`                                                            |
| Release         | `.hermes/release/RELEASE-TEMPLATE.md`, `.hermes/release-notes/` (v1.4.0...v1.4.6) |
| Dev archive     | `.hermes/` - skills/, tmp/ (scratch), scripts/, classification/, notes/, uml/     |
| Maintenance     | `Maintain/` (scripts/, tests/, CHANGELOG.md)                                      |

## Dev loop

- **Pane 0**: `cargo watch -x 'build -p aphrodite -p aphrodite-hermes' -x
'run -p aphrodite'` - instant feedback on every save. Watch BOTH
  packages: `-p aphrodite` alone never rebuilds
  `libaphrodite_hermes.dylib` (a sibling package, so Cargo has no reason
  to touch it) and the plugin keeps running old code while the proxy looks
  alive.
- **Pane 1**: `hermes --profile dev-aphrodite` - test in production.
- Auto-expand is **inert configuration** (parsed, no active consumer).
- Scratch lives in `.hermes/tmp/` (gitignored contents, tracked
  `.gitkeep`); bulky fixtures are gzip/tar.gz'd in place.

## Quality gates - verified results (2026-09-18)

| Gate                                                                                        | Result                                                |
| ------------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| `cargo test -p aphrodite` (lib + bins)                                                      | 406 passed (377 lib + 29 bins), 0 failed, 1 ignored   |
| `cargo test -p aphrodite-hermes`                                                            | 52 passed                                             |
| `python3 crates/aphrodite-hermes/codegen/test_finalize_bindings.py`                         | 23/23 OK                                              |
| `python3 Maintain/tests/test_check_ffi_contract.py`                                         | 13/13 (50 asserts)                                    |
| checker: `python3 Maintain/check_ffi_contract.py`                                           | PASS, 0 violations                                    |
| drift-guard: `diff -q plugins/aphrodite/__init__.py crates/aphrodite/templates/__init__.py` | identical                                             |
| repro: `python3 <sigserve-scratch>/repro.py`                                                | SURVIVED (no crash)                                   |
| `ruff check plugins/aphrodite/`                                                             | 0 errors (2 known pre-existing perf-probe exclusions) |
| `cargo clippy -p aphrodite -- -D warnings`; `npx pyright plugins/aphrodite/`                | clean                                                 |
| `npx prettier --check .hermes/**/*.md`                                                      | clean (tabs, width 100, proseWrap preserve)           |

Release claims are backed by the gate output recorded above.

## Skills

The repo skill library lives in `.hermes/skills/` (66 skills, 65 active + 1
archived), organized by category; the canonical inventory (version, status,
mutation level, successor) is `.hermes/governance/SKILL-MANIFEST.md`. Skills
auto-load (trusted project dir) and are edited in place.

| Category    | Path                                    | Count |
| ----------- | --------------------------------------- | ----- |
| aphrodite   | `.hermes/skills/aphrodite/`             | 19    |
| git         | `.hermes/skills/git/`                   | 7     |
| github      | `.hermes/skills/github/`                | 8     |
| hermes      | `.hermes/skills/hermes/`                | 7     |
| release     | `.hermes/skills/release/`               | 2     |
| docs        | `.hermes/skills/docs/`                  | 2     |
| engineering | `.hermes/skills/engineering/`           | 18    |
| curation    | `.hermes/skills/curation/`              | 2     |
| archived    | `.hermes/skills/benchmark-run-summary/` | 1     |

## Standing rules

- No `pub use` anywhere in `crates/` - `pub(crate) use` and `pub(super) use`
  are the same statement with a narrower audience, and a test-support module
  is not an exemption. The tree is the API: a consumer names the leaf path
  (`Support::WithCCR::Fn`), a facade only declares `pub mod`. A reviewed
  external compatibility contract is the sole exception, and it is written
  down as one. Every card and skill that touches Rust carries this rule.
- Never commit/tag/push unasked; the auto-committer sweeps - verify with
  `git log` / `git submodule status`, not `git status`.
- Development accumulates (never rewritten); tags live ONLY on Current;
  protected paths (`.gitmodules`, workflows, plugin gitlink) never cross a
  transplant; the B4 audit runs before every sync/tag.
- `BINARY_VERSION` bump LAST at tag time - it is a live distribution pointer.
- Env vars override config - keep test env hermetic.
- The preview the model sees must be the FINAL, honest representation of the
  stored payload.
- All `.hermes/**/*.md` stay prettier-clean.

## Reading order

1. This file. 2. `aphrodite-release-flow` (ceremony) +
   `aphrodite-testing-discipline` (how to test). 3. `.hermes/notes/`
   (RELEASE-METHODOLOGY.md, ISSUE-11-LANDED.md, session reports) and
   `.hermes/classification/` (file ownership per phase/kind/layer).
