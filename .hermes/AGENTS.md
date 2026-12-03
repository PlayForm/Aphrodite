# Aphrodite - Development Context

Welcome! You're working on Aphrodite: a blazing-fast CCR compression engine
(Rust binary proxy + Hermes plugin) that turns large tool outputs into tiny
`<<<CCR:hash|type|size>>>` markers so agents keep full context at a fraction of
the token cost. Read this file first - it is the map.

## Current state (verified 2026-12-03)

- **Binary 1.5.0** - `crates/aphrodite` (plus `crates/aphrodite-hermes`,
  `package.json`, `plugins/aphrodite/BINARY_VERSION`). Live values:
  `aphrodite --version` / `aphrodite_stats` (hardcoded doc numbers drift).
- **Layout (ARRT, migrated)** - the tree is the semantic schema, not migration
  input: 1,196 files under `crates/aphrodite/Source` and 246 under
  `crates/aphrodite-hermes/Source` (1,442 total), **zero** `mod.rs`, and no
  kind-named filename (`Fn.rs`, `Struct.rs`, ...). The two `Type.rs` files name
  the domain concept, not a Rust kind. Both crates keep `Source/Library.rs` and
  the binary keeps `Source/Main.rs`. The migration landed as `d20e61c6` (merge
  `aa9c5944`) on the ARRT policy baseline `ab0d45a0`. `rust-source-taxonomy`
  owns the schema - read it before any Rust layout edit - and
  `Maintain/SourceSchema` audits it; `rust-semantic-migration` carries the wave
  gate. The build and the test suite are the standing gates: a structural audit
  proves the graph is well-formed, never that it compiles.
- **Plugin 2.2.0** - `plugins/aphrodite` is a git submodule
  (PlayForm/Aphrodite-Hermes, remote `Source`). It is a **pure loader**: all
  compression/engine logic lives in the Rust dylib
  (`libaphrodite_hermes.dylib`); the FFI bindings are **generated**
  (`_bindings.py` via cbindgen → ctypesgen → finalize) and guarded by
  `test_finalize_bindings.py`.
- **Runtime home `~/.hermes/aphrodite/`** - `aphrodite.toml`, `binaries/`
  (binary + dylib, auto-downloaded/auto-updated), `directives/`, `hotreload/`
  (dylib hot-reloads on mtime), `ccr.db`. The layout self-heals on start
  (re-copies binaries/directives/hotreload).
- **Skills live dev-side** in `.hermes/skills/` (66 skills) and auto-load
  because the repo is listed in `skills.trusted_project_dirs`
  (`~/.hermes/config.yaml`).
- **Issue #11 preview machinery (landed in 1.4.6)** - honest previews: the
  `ok`-collapse is gone, the caller's type hint wins, build/error/linter/log
  arms surface real lines, `total_count` is real. `preview_max_chars` is wired
  end-to-end: env `APHRODITE_PREVIEW_MAX_CHARS` > TOML > default 120; absent key
  = unlimited. A broken/misleading preview is a bug, not cosmetic.
- **The ceremony** - Development builds, Current distributes (snapshot
  transplant, submodule first); the **B4 branch-identity audit gate (I11)** runs
  before ANY sync/tag (keyword-scan both refs for identity leaks); hotfixes work
  directly on Current and cherry-pick back with `-x`. `.githooks/` re-instated
  (2026-09-21) - parent-only hooks (post-commit, post-merge, post-checkout,
  pre-push) auto-commit submodule gitlink updates so pointers are never
  orphaned; they run only in the main parent (superproject guard) and only touch
  real mode-160000 gitlinks.
- **Two version tracks, never conflated**: binary 1.5.x vs plugin 2.2.x.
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

- **Pane 0**:
  `cargo watch -x 'build -p aphrodite -p aphrodite-hermes' -x 'run -p aphrodite'` -
  instant feedback on every save. Watch BOTH packages: `-p aphrodite` alone
  never rebuilds `libaphrodite_hermes.dylib` (a sibling package, so Cargo has no
  reason to touch it) and the plugin keeps running old code while the proxy
  looks alive.
- **Pane 1**: `hermes --profile dev-aphrodite` - test in production.
- Auto-expand is **inert configuration** (parsed, no active consumer).
- Scratch lives in `.hermes/tmp/` (gitignored contents, tracked `.gitkeep`);
  bulky fixtures are gzip/tar.gz'd in place.

## Quality gates - verified results (2026-12-03)

Every row was run on this tree on 2026-12-03. A gate that was not re-run is
absent rather than carried over from an older date; run the plugin Python gates
(`ruff`, `pyright`, the bindings drift-guard) before a release claim.

| Gate                                                                                                              | Result                                       |
| ----------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `cargo check --workspace --release`                                                                               | exit 0                                       |
| `cargo test --workspace --release`                                                                                | 690 passed, 0 failed, 2 ignored; exit 0      |
| `python3 Maintain/check_ffi_contract.py`                                                                          | PASS - 0 violations, 0 warnings              |
| `python3 Maintain/tests/test_check_ffi_contract.py`                                                               | 14/14 cases, 55 asserts                      |
| `python3 crates/aphrodite-hermes/codegen/test_finalize_bindings.py`                                               | 23 tests, OK                                 |
| `cargo run --manifest-path Maintain/SourceSchema/Cargo.toml -- --audit declaration,collision,import,reachability` | 1,442 files, 2,055 definitions; 0 violations |
| `cargo clippy --workspace --all-targets -- -D warnings`                                                           | **exit 101** - 10 diagnostics                |
| `cargo fmt --all --check`                                                                                         | **exit 1** - 5 files                         |
| `npx prettier --check '.hermes/**/*.md'`                                                                          | exit 0                                       |

Two gates are red and neither is cosmetic. All five `cargo fmt` diffs and all
ten clippy diagnostics sit in files the migration rewrote, so they are migration
debt rather than old noise: an unused `Guarded` import in
`Configuration/Test/Apply/Template.rs`, a collapsible `if` in
`Hook/ToolResult/Select.rs`, and five `use crate::{...}` ordering diffs. Fixing
them is the next repair card, not a release claim.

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

- No `pub use` anywhere in `crates/` - `pub(crate) use` and `pub(super) use` are
  the same statement with a narrower audience, and a test-support module is not
  an exemption. The tree is the API: a consumer names the leaf path
  (`Support::WithCCR::Fn`), a facade only declares `pub mod`. A reviewed
  external compatibility contract is the sole exception, and it is written down
  as one. Every card and skill that touches Rust carries this rule.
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
