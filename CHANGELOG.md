# Changelog

## v1.8.3 - Conversation-start directive injection (`inject_once`) + dependency refresh (2026-12-25)

The active-directive block was re-rendered on every `pre_llm_call`: a session
with `focus` / `foresight` / `lazy` active paid for the full directive bodies
on every turn, not only the opening one. `[directives] inject_once = true`
makes that block a conversation-start orientation instead - rendered on
`turn_counter == 0` and suppressed afterwards - while the default (`false`)
stays unchanged so a `swap` still takes effect on the very next turn.

- **Feature (directives)**: new `[directives] inject_once` key (default `false`,
  env override `APHRODITE_DIRECTIVES_INJECT_ONCE`), loaded into
  `AphroditeState::directives_inject_once`. `flow::active_directive_context`
  returns an empty section once `turn_counter > 0` when the flag is set, and
  both `build_turn_context` and `hooks::pre_llm_call` route through it so the
  two render paths cannot disagree.
- **Config + docs**: `aphrodite.toml.example`, the embedded
  `crates/aphrodite/templates/aphrodite.toml` template,
  `docs/config/aphrodite-toml.md` and `docs/plugin/directives.md` document the
  key, the env override and the updated frequency row.
- **Tests**: `test_directives_inject_once_renders_on_turn_zero_only` and
  `test_directives_default_repeat_every_turn` cover both modes.
- **Dependencies**: `notify` `8.2.1 -> 9.0.0` in `aphrodite` and
  `aphrodite-hermes`; `aphrodite-headroom-core` stays `0.2.1` (already
  published, so `Publish-Headroom-Core` short-circuits).
- **CI action pins**: `softprops/action-gh-release` v3.0.4 -> v3.1.0,
  `EmbarkStudios/cargo-deny-action` v2.1.3 -> v2.1.5, `dtolnay/rust-toolchain`
  commit pin refreshed, dev `prettier` `3.10.1 -> 3.10.3`.
- **Version track**: `crates/aphrodite` + `crates/aphrodite-hermes` + the
  `aphrodite-hermes` dependency pin + `package.json` -> `1.8.3`, README
  release badge -> v1.8.3; `plugin.yaml` `2.3.4 -> 2.3.5` with its
  `install_message` header and the plugin README badge. `SECURITY.md` and
  `Maintain/SECURITY.md` name the `1.8.3` / `2.3.5` pairing.

## v1.8.2 - Hook path fully bounded: no lock in the dispatch path can outlive an abandoned worker (2026-11-27)

A wedge release. `1.7.0` made the per-session `AphroditeState` lock bounded and
fail-open, but the hook dispatch path still crossed four unbounded
`Mutex::lock()` sites, so one abandoned worker was enough to park every later
hook and force a gateway restart (issue #60: `hermes-hook-_dispatch` threads
dumped inside `_call_json`'s plain `ctypes` call, which cannot time out a Rust
block - Hermes abandons the worker at `plugins.hook_callback_timeout`, and the
abandoned worker keeps whatever mutex it held, forever).

The fourth site was worse than "unbounded": `record_session` held the
`SESSION_PARENTS` guard across `session_chain()`, which re-locks that same map.
`std::sync::Mutex` is not reentrant, so **every subagent `pre_llm_call`**
(child session id ≠ parent) parked its hook thread permanently on the second
lock - the subagent-shaped wedge that hit delegated sessions first. The guard
is now scoped to the insert, and a regression test (`test_record_session_with_parent_does_not_deadlock`)
exercises a root → child → grandchild chain: before the fix that test hangs,
which is exactly the failure mode.

- **Fix (locks)**: new `crates/aphrodite/src/sync.rs` exposes
  `aphrodite::sync::bounded` - `try_lock` in a loop behind a ~100 ms wall-clock
  deadline with poison recovery - and every hook-path lock now uses it: the
  bridge's `lock_bounded` delegates to it instead of carrying its own copy, the
  debug module's `LAST_SESSION`, `SESSION_PARENTS` and `FLAG_CACHE` mutexes are
  bounded, and so is the core logger's `ROOT_SESSION` (`note_root_session` /
  `current_root_session`).
- **Fix (registry)**: `session_state()` resolves `config_template()` **before**
  taking the `SESSIONS` registry lock (first init runs `Config::load()` TOML
  I/O and may spawn the config watcher - under the registry lock that made every
  hook dispatch wait on the filesystem) and hands back a throwaway state seeded
  from the template when the registry lock is wedged, the same degradation
  `with_shared` already used. `for_each_session` takes the registry read
  bounded too and reports "keep watching" so a reload is retried on the next
  filesystem event.
- **Fix (degrade contract)**: each skip is the cheapest correct answer rather
  than a silent loss - a wedged `LAST_SESSION` still persists `session.current`
  (the file `last_session()` falls back to), a wedged `FLAG_CACHE` still reads
  the flag file (uncached), and a wedged `SESSION_PARENTS` treats the session as
  its own root so flag resolution stays per-session instead of blocking.
- **Version track**: `crates/aphrodite` + `crates/aphrodite-hermes` + the
  `aphrodite-hermes` dependency pin + `package.json` → `1.8.2`, README release
  badge → v1.8.2; `plugin.yaml` `2.3.2 → 2.3.3` with its `install_message`
  header and the plugin README badge. `aphrodite-headroom-core` stays `0.2.1`.
- **Tests**: `cargo test -p aphrodite -p aphrodite-hermes` ✅ 580 passed
  (500 + 16 + 2 + 62), 0 failed, 1 ignored - including the new deadlock
  regression and the existing wedged-lock probe
  (`probe_wedged_session_lock_degrades_fail_open`). `cargo clippy --lib -p
  aphrodite -p aphrodite-hermes -- -D warnings` ✅ · `rustfmt --check` on every
  touched file ✅.

## v1.8.1 - Docs catch up to the engine, ASCII ellipsis markers, compile-time debug gate (2026-11-14)

A documentation and wording release with two engine-side consequences. The docs
tree stops advertising a version it does not own (`docs/README.md` said "1.6.6
binary / 2.2.6 plugin" two releases after that pairing shipped) and now points at
the manifests and the newest changelog entry instead, the README gains the
sections a new install actually needs - LLM provider configuration, a
"Verify it's running" check, "See It Work", session lifecycle, directives - and
the retention work that shipped in `1.8.0` is finally documented where operators
look for it (`docs/ccr/backends/sqlite.md` "Retention: Space Caps",
`docs/metrics/prometheus.md` "Retention and Eviction Telemetry",
`aphrodite.toml.example`, and the backend expiry table in
`docs/ccr/lifecycle.md`).

The two behaviour changes are small and deliberate. **Truncation markers are
ASCII now**: every preview cap and directive cap emits `...` instead of `U+2026`,
with the cap arithmetic adjusted so the marker still fits inside the budget
(`apply_preview_cap` keeps the closing `]`; the directive cap keeps its exact
`MAX_COMBINED_CHARS` / `MAX_DIRECTIVE_CHARS` character count). And the dev-only
`aphrodite_debug` tool is **gated at compile time** instead of being stripped by
hand at release staging: `cargo build --release` registers exactly the 13
declared production tools, a debug build registers 14, and the catalog test
asserts whichever profile it is compiled under. Binary `1.8.0 → 1.8.1`; plugin
`2.3.1 → 2.3.2`; `aphrodite-headroom-core` `0.2.0 → 0.2.1`.

- **Chore (plugin track)**: `plugin.yaml` `2.3.1 → 2.3.2` with its
  `install_message` header and the plugin README badge. The cycle had already
  moved plugin content - the `rhai pinned` correction, the regenerated in-tree
  `SHA256SUMS.txt`, `BINARY_VERSION 1.8.1` - leaving three commits past `v2.3.1`
  with no release, so the version advances and is tagged `v2.3.2` alongside this
  binary.

- **Fix (dependency security)**: `rusqlite` `0.40.2 → 0.41` in the owned headroom
  fork, pulling `libsqlite3-sys` `0.39.1` / bundled SQLite 3.54.1. Closes
  RUSTSEC-2026-0459 (CVE-2026-119375): a database opened together with a sibling
  `-wal` whose page size differs could return uninitialized page-cache bytes to
  ordinary queries. No API reaches the parent - `CcrStore`, `SqliteCcrStore` and
  the retention surface are unchanged. `rustls` 0.23.46, `rustls-webpki`
  0.103.17 and `webpki-roots` / `webpki-root-certs` 1.0.12 resolve without
  constraint changes, so `cargo deny check` is clean on all four categories.
- **Fix (lint, floating nightly)**: five `clippy::unnecessary_to_owned` hits from
  `.contains(&x.to_string())` in `directives/action.rs`, `hooks.rs`,
  `resolve/recursive.rs` and `proxy.rs`, surfaced when CI's floating nightly
  moved to clippy 0.1.102. Rewritten as `iter().any(|i| i == x)`.

- **Fix (tool catalog)**: `aphrodite_debug` is now behind `#[cfg(debug_assertions)]`
  in `schemas.rs` / `tools.rs` / `debug.rs` rather than removed from the release
  tree during staging. The staging strip was a manual step that had to be
  repeated every ceremony and silently diverged from `Development`; the gate is
  the same contract enforced by the compiler. `hermes plugins validate` rule 6
  (13 declared tools) holds for a release dylib without touching the tree.
- **Chore (preview + directive truncation)**: `U+2026` → `...` in
  `preview/builders/cap.rs`, the per-type preview builders, the directive
  builders/loader, and the default marker hint. `apply_preview_cap` takes
  `max_chars - 4` and appends `...]`; the directive cap keeps
  `MAX_DIRECTIVE_CHARS` + 3 and `MAX_COMBINED_CHARS` + 4. Tests updated to the
  new character counts.
- **Docs (README)**: new sections - LLM provider configuration, Verify it's
  running, See It Work, Session Lifecycle, Directives, Features; corrected
  tuning defaults (`engine_threshold_pct` 30, `terminal_threshold` 256,
  `code_multiplier` 1.0, `retrieve_guidance = "minimal"`, `ccr_marker_hint`
  off); `aphrodite.toml.example` documents the `store_max_entries` /
  `store_max_bytes` retention caps and their restart semantics.
- **Docs (tree)**: `docs/README.md` and `docs/architecture/README.md` no longer
  pin a binary/plugin version; `docs/ccr/content-types.md` links retargeted to
  `docs/classification/content-types.md`; the `table` classifier row's escaped
  pipe fixed; preview-shape table refreshed; sqlite and prometheus pages gain
  the retention/eviction sections.
- **Chore**: `.gitignore` ignores `*.mp4`; `.githooks/{pre-commit,post-checkout}`
  whitespace-normalized (`>/dev/null` → `> /dev/null`).

## v1.8.0 - Bounded CCR store: retention caps, index-driven sweep, truthful telemetry (2026-11-08)

The SQLite CCR store gains a **space** bound to go with its time bound, and
retrieval stops paying for store size. `ccr_ttl_seconds` only ever bounded the
store in _time_ - a burst of compression inside one TTL window was unlimited in
rows and bytes - so `[compression] store_max_entries` / `store_max_bytes` now
evict the least-recently-accessed rows past either cap (`0` = unlimited,
trim-at-open for an already-oversized DB). The expiry sweep no longer runs
un-debounced on every `get`: it shares the 60 s debounce and is index-driven,
which took a missing-hash `POST /retrieve` from **37.40 ms to 0.22 ms** on a
300k-row / 182 MB store. Two metrics that were read as store occupancy turned
out to be fiction - `fill_pct` is compression headroom (90.0 on a fresh process
with an _empty_ store) and `/stats`' `ccr_store.entries` came from atomics that
nothing incremented - so both are now labelled or made live. Binary `1.7.0 →
1.8.0`, plugin `2.3.0 → 2.3.1`, `aphrodite-headroom-core` `0.1.3 → 0.2.0`.

- **Feature (store retention)**: `[compression] store_max_entries` (default
  `100000`) and `store_max_bytes` (default `536870912`, payload bytes =
  `SUM(LENGTH(original))`, not file size) with LRU eviction by
  `last_accessed`; `0` = unlimited; env `APHRODITE_STORE_MAX_ENTRIES` /
  `APHRODITE_STORE_MAX_BYTES`; caps apply at store open (not hot-reloaded) and
  an already-oversized DB is trimmed at open. An evicted hash is a retrieval
  miss, exactly like an expired one.
- **Fix (store, retrieval cost)**: `get` ran the expiry sweep un-debounced,
  making retrieval O(rows) behind the connection mutex - measured 0.15 ms on an
  empty store, 27 ms at 100k rows, 37.40 ms at 300k. The sweep now shares the
  60 s debounce (the lookup predicate still refuses expired rows, so correctness
  is unchanged) and runs index-driven via `ccr_entries_expiry` (expression index
  on `last_accessed + ttl_seconds`) and `ccr_entries_created`; schema version 3.
- **Fix (telemetry, `/health`)**: `fill_pct` is
  `100 - compression_ratio_ema/20` clamped to `[1, 99]` - compression headroom,
  not store occupancy - so `/health` now reports
  `fill_pct_kind: "compression_headroom"` and `store_entries` beside it.
- **Fix (telemetry, `/stats`)**: `ccr_store.entries` / `bytes_approx` came from
  two `AtomicU64`s that were never incremented (a full store reported
  `entries: 0`). The fields now read the live backend; `/stats/db` gained
  `max_entries`, `max_bytes`, `evicted_total`, `freelist_bytes`.
- **Feature (headroom fork, 0.2.0)**: `SqliteCcrStore::open_with_limits` +
  `max_entries()` / `max_bytes()` / `evicted_total()`; purge and eviction report
  exact freed rows/bytes via `DELETE ... RETURNING LENGTH(original)`; maintained
  entry/byte counters so `len()` is O(1).
- **Fix (plugin loader, 2.3.1)**: a missing `aphrodite.toml` is now reported
  instead of inferred - with no config the binary falls back to a single
  token-mode listener on the first port (second proxy never binds) and every
  `[compression]` knob, including the new retention caps, is absent.
- **Docs**: `[compression]` retention block in the shipped template; new rows in
  `docs/config/aphrodite-toml.md` and `docs/config/env-vars.md`; `/health` and
  `/stats/db` semantics in `docs/proxy/handlers.md`; counter inventory corrected
  in `docs/proxy/architecture.md`; plugin README config sample.
- **Chore (versions)**: binary crates + `aphrodite-hermes` pin + `package.json`
  → `1.8.0`; `plugin.yaml` + `install_message` → `2.3.1`; headroom fork crate +
  parent pin → `0.2.0`. `BINARY_VERSION` deliberately unchanged - it is bumped
  LAST, after the `Aphrodite/v1.8.0` assets exist.
- **Upstream sync (vendored headroom fork)**: the fork merged
  `headroomlabs-ai/main` @ `bb8d18a5` into its `Current` (merge commit
  `d4558b7c`; the fork was 396 commits behind / 49 ahead, merge-base
  `c365c7ff`). 463 conflicted paths, all resolved by hand: 437 took upstream
  where no fork invariant existed (fork side preserved under
  `.hermes/tmp/merge-fork-side`), 3 deleted because upstream removed them,
  6 hand-merged to keep fork work - the exact-pin `Cargo.toml`s with the `ml`
  feature default-OFF, the `ml`-gated parity comparator, and the CCR store
  retention feature in `sqlite.rs`. Post-merge repairs, each caught by the
  gate that surfaced it: fork-workspace `cargo build` (proxy package name +
  `headroom-core` alias, release-profile key, missing `pub mod vendor`,
  `CcrStore` trait defaults with sqlite delegating, duplicate test module)
  and `cargo clippy -D warnings` (edition-2024 pattern bindings in
  `anchor_selector.rs`).

### Infrastructure

- crates.io availability check: `curl -A <ua> https://crates.io/api/v1/crates/aphrodite` (and `.../aphrodite-hermes`, `.../aphrodite-headroom-core`) - `max_version` 1.7.0, 1.7.0, 0.1.3; `1.8.0` / `1.8.0` / `0.2.0` free.
- `cargo check -p aphrodite -p aphrodite-hermes` ✅ (0 errors); `cargo tree -i aphrodite-headroom-core` → `0.2.0` from the path dep.
- Tests: `cargo test -p aphrodite --lib` ✅ 500 passed / 0 failed / 1 ignored; `cargo test -p aphrodite-headroom-core --lib` ✅ 996 passed / 0 failed / 1 ignored (incl. 9 store tests: entry-cap LRU order, byte-cap eviction, overwrite-is-not-a-new-row, trim-at-open, index plan, stats; count is post-upstream-sync).
- Lint/format: `cargo clippy -p aphrodite -p aphrodite-headroom-core --lib -- -D warnings` ✅; `cargo clippy -- -D warnings` ✅ in the fork workspace for `headroom-core` and `headroom-parity`; `cargo fmt --check` ✅ parent crates and `headroom-core` (`headroom-parity` stays non-conformant with the inherited `hard_tabs` config - pre-existing, untouched); `ruff check plugins/aphrodite/` ✅; `pnpm run Check:FFI` ✅ 0 violations.
- Store probe (release binary, 300k-row store): `/health` `fill_pct 90.0` + `store_entries 300000`; `--store-max-entries 5000` trims to 5000 with `evicted_total 295000`; median `POST /retrieve` 0.22 ms (pre-fix 37.40 ms, same data).
- Known pre-existing reds (not touched by this release): `pnpm run FormatCheck` (2 files - `.githooks/post-checkout`, `.githooks/pre-commit`; the CRLF/eol trap for extensionless hooks); plugin `test_data_dir_honours_aphrodite_home` fails identically at `HEAD`.

## v1.7.0 - Feature port: TOML templates, auto-expand, context engine, live containers, scripting, caps (2026-10-13)

The large feature port lands (HEAD 190f5f6b): TOML-driven marker-block and
prompt templates, auto-expand resolving tool outputs inline instead of
emitting CCR markers, the context engine's default-on middle-turn archiving, the
live-container progressive-retrieve consumer paths, the Rhai micro-script
engine, and recursion-depth/request-body-size config caps wired into resolve
and the proxy. Binary `1.6.6 → 1.7.0`, plugin `2.2.6 → 2.3.0`.

- **Feature (templates, TOML)**: parseable `[templates]` config section;
  marker-block and prompt templates wired into the renderer (pre-Rust port).
- **Feature (compression, auto-expand)**: `resolve` expands tool outputs
  inline instead of emitting CCR markers.
- **Feature (context engine, default-on)**: middle-turn archiving +
  `engine_offload` prompt injection (pre-Rust port of `_engine.py`).
- **Feature (live containers)**: `APHRODITE_LIVE_CONTAINER` config knob,
  live-container consumer paths, and progressive serve-on-retrieve (pre-Rust
  port of `_hooks/live.py`).
- **Feature (scripting)**: Rhai micro-script engine port (`scripting.rs`).
- **Feature (caps)**: recursion-depth and request-body-size config caps wired
  into resolve and the proxy.
- **Feature (debug)**: `APHRODITE_DEBUG` env-gated structured debug logger.
- **Fix (hermes bridge, shared-gateway lock wedge)**: per-session state
  registry + bounded lock acquisition + fail-open degrade in the dylib
  (`crates/aphrodite-hermes`) - multi-session gateways (parent + subagents)
  no longer contend on one global state lock.
- **Chore (shipped defaults refresh)**: thresholds 256/2048/256/1024,
  `code_multiplier` 1.0, `engine_threshold_pct` 30, `preview_max_chars`
  unlimited, `auto_reload` true, and `[directives] active =
["lazy", "lazy-eval", "foresight"]`.
- **Refactor (templates)**: `TemplatesConfig` moved into state so the dylib
  path compiles without the `proxy` feature.

### Infrastructure

- crates.io availability check: `curl -A <ua> https://crates.io/api/v1/crates/aphrodite` and `.../aphrodite-hermes` - `max_version` 1.6.6, 1.7.0 free.
- `cargo build --release -p aphrodite -p aphrodite-hermes` (host target aarch64-apple-darwin).
- `shasum -a 256 target/release/aphrodite target/release/libaphrodite_hermes.dylib` → `SHA256SUMS-aarch64-apple-darwin.txt`; assembled `SHA256SUMS.txt` with the Finalize contract header (`BINARY_VERSION: 1.7.0` + `# GENERATED BY` line).
- `cargo check -p aphrodite -p aphrodite-hermes` (post-bump verification).
- **Release note**: [release-notes-v1.7.0.md](.hermes/release-notes/release-notes-v1.7.0.md)

## v1.6.6 - Catalog review: prefetch path guard, setup hardening, opt-in context engine (2026-10-07)

The second `hermes-agent` catalog-review release (PR 118488, review
5441199534): `aphrodite_prefetch` refuses sensitive paths outright,
`aphrodite setup` never touches the Hermes plugin directory (report-only,
points at the download scripts), the dylib arm refuses installs when the
in-tree checksums are missing, and the context engine is re-described as
opt-in with a `requires_hermes` floor. Config and docs are re-audited 1:1
against the parsers. Binary `1.6.5 → 1.6.6`, plugin `2.2.5 → 2.2.6`.

- **Fix (prefetch, path guard)**: `aphrodite_prefetch` refuses `.env`,
  `auth.json`, `~/.ssh`, the Hermes home, and non-file paths with
  `ReadOutcome::Refused` + `refuse_reason` instead of reading them.
- **Fix (setup, plugin-dir guard)**: `aphrodite setup` treats the Hermes-home
  plugin directory as report-only - no symlink removal/create, no writes, no
  deletes; the notice points at `bash download.sh` / `pwsh download.ps1`.
- **Fix (setup, dylib checksums)**: the dylib arm hard-refuses (`Err`) when
  the in-tree `SHA256SUMS.txt` is missing or has no entry for the target.
- **Fix (setup, hints)**: the shim carries the explicit download-script
  hints; `plugins/aphrodite/__init__.py` and
  `crates/aphrodite/templates/__init__.py` stay byte-identical (drift-guard).
- **Feature (plugin, opt-in context engine)**: description corrected to
  "opt-in context engine" - registration is `APHRODITE_CONTEXT_ENGINE=1`
  (TOML `compression.context_engine` defaults true); `requires_hermes:
">=0.20.2"` (first Hermes release with `pre_tool_call` `modify`).
- **Feature (plugin, Disclosure)**: `plugin.yaml` and the parent `write.rs`
  description disclose the `pre_tool_call` behavior (auto-backgrounds long
  terminal/process commands, rewrites chained terminal commands when enabled).
- **Chore (repo, config 1:1 audit)**: both TOMLs mutually consistent + 1:1
  with the parsers; dead `[templates.*]` subtree and `compression.prefetch`
  removed; `chain_split_min/max_segments` and `defaults.api_url/model` added;
  unwired keys annotated.
- **Docs**: 21 doc files fixed (thresholds, 13 tools, 30-type classifier, no
  hot-reload claims, explicit `bash download.sh` install, endpoints table,
  version stamps 1.6.5 → 1.6.6).

## v1.6.5 - Catalog review: mandatory in-tree checksums + no legacy home adoption (2026-10-05)

A plugin-hardening release driven by the `hermes-agent` catalog review
(PR 118488, teknium1): the native-library download now verifies against the
in-tree `SHA256SUMS.txt` **only** - refusing to install when it is missing,
when its `BINARY_VERSION` does not match, when the target has no entry, or
when an asset has no entry - and the runtime-home lookup no longer falls back
to the legacy `~/.hermes/aphrodite` home. Binary `1.6.4 → 1.6.5`, plugin
`2.2.4 → 2.2.5`.

- **Fix (plugin, checksum verification)**: `download.sh` / `download.ps1`
  stop fetching the release-hosted per-target sums and warn-and-skip paths.
  The pinned tree's in-tree `SHA256SUMS.txt` is now the only checksum source
  of truth: missing file, `BINARY_VERSION` mismatch, missing target block, or
  missing asset entry is a hard refusal (exit 1), and a missing
  `shasum`/`sha256sum` tool is a hard refusal rather than a skipped check.
- **Fix (plugin, runtime home)**: `_runtime_home()` drops the legacy
  `~/.hermes/aphrodite` adoption. A non-default `HERMES_HOME` with no install
  reports "not installed" instead of quietly sharing one runtime home across
  profiles (`$APHRODITE_HOME` override and `<hermes-home>/aphrodite` remain
  the only homes; the now-dead adoption helpers and their `tempfile` import
  are removed).
- **Fix (plugin, manifest)**: `plugin.yaml` description text corrects
  "14 tools" → "13 tools" - the release dylib registers exactly the 13
  declared tools (`aphrodite_debug` is `debug_assertions`-gated out of
  release builds), matching what `hermes plugins validate` enforces.
- **Chore (repo, template sync)**: `crates/aphrodite/templates/__init__.py`
  re-synced byte-identical to the plugin shim (drift-guard) so the fix ships
  in every `aphrodite setup`-written loader.

## v1.6.4 - Publish chaining + shim import hygiene + cross-repo child push (2026-09-25)

A release-infra and plugin-hygiene release over v1.6.3. The shim's runtime-home
decision export moves from import time to `register()` (a module import now
has ZERO environment side effects - CI runs every test in one process, and the
import-time export made `layout_check` heal against the real runner home,
breaking Development's Python FFI checks); Publish.yml stops racing the build
and starts only after the same tag's Build.yml run completed successfully;
and Build.yml's Finalize can finally push the in-tree checksums to the child
repo (the 1.6.3 Finalize 403). Binary `1.6.3 → 1.6.4`, plugin `2.2.3 → 2.2.4`.

- **Fix (plugin, import hygiene)**: the `APHRODITE_HOME` /
  `APHRODITE_DIRECTIVES_DIR` exports move from import time into a new
  `_export_runtime_home_env()` called at the top of `register()` - the dylib,
  directives materialize, and the proxy child still inherit the same F1
  decision, but a mere `import` of the shim no longer mutates the process
  environment (which broke every layout_check test in CI's single-process
  pytest run: the leak made the heal target the real `/home/runner` home).
  Regression test `test_import_never_leaks_env`; the CI-shaped repro (shim
  import + full layout suite in one process) passes 15/15.
- **Chore (CI, publish chaining)**: `Publish.yml` switches from the tag-push
  trigger to `workflow_run` on Build.yml completion - publishing can never
  race or precede the build, and the gitlink bump can never run before
  Finalize pushed the child SHA256SUMS commit. Every Publish job is gated on
  `conclusion == 'success'` + the triggering tag, every checkout is pinned to
  that tag (the published code is exactly the code Build tested), and the
  concurrency group is keyed on the tag.
- **Chore (CI, cross-repo child push)**: Build.yml's Finalize pushes the
  in-tree `SHA256SUMS.txt` to `PlayForm/Aphrodite-Hermes` with the
  `PLAYFORM_RELEASE_PAT` Release-environment secret (`GITHUB_TOKEN` is scoped
  to the parent repo and cannot push to the child - the 1.6.3 Finalize 403);
  the step drops the parent token's extraheader and fails loudly with an
  `::error::` when the secret is missing. Manual child-push fallback no
  longer needed at release time.

## v1.6.3 - One runtime-home decision for both halves (2026-09-25)

Fixes issue #40: the plugin's Python shim and its Rust half (dylib + proxy
binary) each resolved the runtime home on their own - the shim from
`$HERMES_HOME`, the Rust side from `$HOME` - so whenever `HERMES_HOME !=
$HOME/.hermes` (the shipped Docker image, profile gateways) the shim looked
for binaries in a directory that never existed, disabled the plugin, and
orphaned the previous runtime home (config incl. the provider API key,
`ccr.db`). The runtime home is now ONE decision shared by both halves.
Binary `1.6.2 → 1.6.3`, plugin `2.2.2 → 2.2.3`.

- **Fix (issue #40, runtime home)**: the shim resolves the runtime home once
  at import (`$APHRODITE_HOME` override → `<hermes-home>/aphrodite` →
  `~/.hermes/aphrodite`) and exports it to the Rust half through
  `APHRODITE_HOME` + `APHRODITE_DIRECTIVES_DIR` (env setdefault), so the
  dylib and the spawned proxy binary agree by construction; per-Hermes-home
  isolation (profiles) now extends to the Rust half. The startup log names
  the decision: `runtime home: <path> (decided by ...)`.
- **Fix (issue #40, upgrades)**: when the Hermes-home-derived home holds no
  install but the pre-2.2 `~/.hermes/aphrodite` does, the legacy home is
  ADOPTED with a one-line warning (never migrated), so upgrades keep finding
  `binaries/` and `aphrodite.toml`. Adoption never fires for throwaway
  homes (catalog-validate probe scratch, `~/.hermes/cache/scratch`,
  `/tmp/hermes-*`), preserving the probe's isolation from the real install.
- **Fix (issue #40, layout heal)**: `layout_check.py` follows the same
  single decision (`APHRODITE_HOME` when set), so required dirs are never
  (re)created under a second, shadow home; a relative `APHRODITE_HOME` now
  warns.
- **Fix (issue #40, Rust side)**: new shared `home` module
  (`crates/aphrodite/src/home.rs`) - `runtime_home()`, `config_path()`,
  `directives_dir()`, `ccr_db_path()` - consumed by the engine binary
  (config fallback, ccr.db, config watcher), `aphrodite setup` (bootstraps
  the Hermes home the plugin will use), and the dylib (directives
  provisioning, debug flags); `$HERMES_HOME` is honored with the same
  precedence as the shim. The unused `dirs` dependency is dropped from
  `aphrodite-hermes`.
- **Hardening**: the shim import can never raise on a hostile environment
  (degraded fallback + warning); empty env overrides fall through to the
  next precedence level; tilde expansion on Rust env paths; the layout
  heal never crashes on symlink loops.
- **Tests**: new `tests/test_runtime_home.py` (8 subprocess cases: default,
  HERMES_HOME, explicit override, legacy adoption, both-installs,
  temp/scratch homes, hostile env); `tests/test_layout_check.py` +1
  APHRODITE_HOME-relocation case; Rust `home::tests` 7 cases (precedence
  matrix, tilde, empty values, degraded); directives precedence tests
  updated for the HERMES_HOME step.
- **Docs**: plugin README gains the "Runtime home (one decision, shared by
  both halves)" section incl. the ≤ 2.1.5 upgrade note;
  `docs/config/env-vars.md` `APHRODITE_HOME` / `HERMES_HOME` rows corrected
  (they previously documented the two-half divergence as behavior).
  Fixes #40.

## v1.6.2 - Release-infra SHA256SUMS regeneration + version track (2026-09-24)

A version-track release pairing plugin v2.2.2 with binary 1.6.2. Its one
functional fix: the release workflows on Current regain the in-tree
`plugins/aphrodite/SHA256SUMS.txt` regeneration (Build.yml Finalize,
committed inside the plugin submodule) and the child-gitlink advance
(Publish.yml) that were lost during the 1.6.0 identity-restore. No Rust
code in the 1.6.1 → 1.6.2 range.

## v1.6.1 - Plugin manifest cleanup + version track (2026-09-24)

A patch release pairing the plugin's catalog-cleanup with the binary
version track: `provides_tools` now declares exactly the 13 production
tools the release dylib registers - the dev-only `aphrodite_debug` tool
(`debug_assertions`-gated out of release builds) is removed, closing the
catalog-review rule-6 mismatch on the pinned tree. Plugin v2.2.1,
`BINARY_VERSION` 1.6.1; the pinned nightly-2026-05-01 rustfmt
canonicalization is carried from 1.6.0.

## v1.6.0 - Config diagnostics + opt-in config auto-reload (2026-09-24)

Makes config failure visible and config changes live (issue #38): a
found-but-broken `aphrodite.toml` used to fall back to defaults with zero
indication - `tracing::warn!` is a silent no-op in the Hermes dylib path
and the engine binary loaded config before initializing its own subscriber.
Parse-failure warnings now fall back to stderr on every surface,
`aphrodite_stats` reports `config_error` ("defaults in effect (parse
failed)" vs "config not set"), and `[compression] auto_reload = true`
(opt-in, env `APHRODITE_AUTO_RELOAD`) re-applies config fields live on
save. Also fixes the real `is_char_boundary` panic behind #38 (a byte-slice
of a UTF-8 header value in the proxy's dev-mode request log), makes
`aphrodite_reload` surface broken TOML instead of discarding it silently,
and isolates the benchmark cells behind a per-variant `HERMES_HOME` matrix.
Binary `1.5.1 → 1.6.0`, plugin `2.1.5 → 2.2.0`. Fixes #38.

## v1.5.1 - Headroom fork publication 0.1.3 (2026-09-21)

The headroom publication release: the fork's accumulated changes - upstream
sync `43dc9836`, the nightly-toolchain migration, and the packaging/deps
fixes - finally reach crates.io as `aphrodite-headroom-core` 0.1.3,
replacing the stale July 0.1.2 that external consumers of 1.5.0 still
resolved against. The parent pin in `crates/aphrodite` moves 0.1.2 → 0.1.3
and the fork gets tag `aphrodite-v0.10.0`. Plugin `2.1.4 → 2.1.5`.

## v1.5.0 - Edition-2024 + atomization + debug tool (2026-09-20)

The edition-2024 + atomization release: the workspace toolchain moves to
the latest nightly and Rust 2024 edition (unsafe-attr exports, let-chains),
the flat `src/*.rs` files are promoted into per-item module trees
(`state/`, `preview/`, `directives/`, `marker/`, `resolve/`, `setup/`,
`struct_extract/`, `config/`), and the `chrono` dependency is dropped.
Adds the `aphrodite_debug` tool (per-session debug toggle that survives
dylib hot-reloads via a persisted session id) and lands two full inspection
waves of correctness fixes across the state engine, catalog, session
lifecycle, hooks pipeline, proxy, retrieve, and config loader - including
O(1) inline-store LRU promotion, poisoned-lock HTTP 500s, and
found-but-broken-config warnings. Binary `1.4.6 → 1.5.0`, plugin
`2.1.4 → 2.2.0`.

## v1.4.5 - Config template refresh + provider-neutral defaults (2026-09-16)

Follow-up over v1.4.4 (already published to crates.io) that equalizes the
shipped config artifacts with the current engine schema and removes
provider-specific defaults. Binary `1.4.4 → 1.4.5`.

- **Chore (config):** refreshed `templates/aphrodite.toml` and
  `aphrodite.toml.example` to the full current schema (previews/marker/reverse
  templates, `poll_worker`, `chain_split`, `navigation`, current thresholds and
  auto-expand defaults) - both are now equal, explicit, pre-configured configs;
  the repo-root `aphrodite.toml` is removed (gitignored, unused).
- **Fix (config):** removed the DeepSeek `api_url`/`model` defaults and the
  provider-specific key fallbacks (`DEEPSEEK_API_KEY`, `HEADROOM_DEEPSEEK_KEY`)
  from code and configs - the upstream is now fully user-configured via
  `APHRODITE_API_URL` / `APHRODITE_MODEL` / `APHRODITE_API_KEY`.
- **Chore (docs):** dropped `references/headroom-publish.md` from Current
  (Development-only artifact).

## v1.4.4 - Setup reliability hotfix (2026-09-16)

Hotfix over v1.4.3 that un-breaks `aphrodite setup` for `cargo install` users:
setup hard-required the core `libaphrodite` cdylib, which GitHub Releases does
not publish (Build.yml ships only the `aphrodite-<target>` binary and the
`libaphrodite_hermes-<target>` plugin dylib) - so the download fallback 404'd
and aborted setup before the Hermes registration could complete. The core dylib
is now best-effort. Binary `1.4.3 → 1.4.4`, plugin `BINARY_VERSION 1.4.3 →
1.4.4`.

- **Fix (setup):** `copy_dylibs` treats the core `libaphrodite` cdylib as
  optional - copied when found locally, otherwise a clear warning is printed
  and setup continues. Only `libaphrodite_hermes` is hard-required: it is the
  dylib the Hermes plugin actually loads via ctypes. The core cdylib exists
  only for external embedders and is not published on Releases, so requiring
  it made every `cargo install` → `aphrodite setup` run fail with a 404.
- **Chore (plugin tree):** dropped the phantom self-referential gitlink
  `plugins/aphrodite` (a stray 160000 entry pointing at its own commit, swept
  into the tree alongside the ruff reformat) - the plugin repo no longer
  contains a `plugins/` folder.
- **Chore (version):** plugin `BINARY_VERSION` 1.4.3 → 1.4.4 so the plugin
  auto-downloads the hotfixed binary.

## v1.4.3 - Development-branch release pipeline, directives override, and plugin hardening (2026-09-15)

A feature and hardening release over v1.4.2 that moves release preparation onto
the `Development` branch, adds an environment override for directives
discovery, ships the plugin hardening layer (Windows multi-home dylib reuse,
side-effect-free PID probe, install-flow auto-download), and lands real-corpus
benchmark tooling. Binary `1.4.2 → 1.4.3`, plugin `2.1.2 → 2.1.3`.

- **Feature (release pipeline):** release preparation now runs on `Development`
    - the release script derives `RELEASE_BRANCH` from the current HEAD instead of
      hardcoding a branch, and `Check.yml`/`Build.yml` workflow triggers are
      restricted to the `Development` branch (tags + GitHub releases remain a
      `Current`-side ceremony).
- **Feature (directives):** `APHRODITE_DIRECTIVES_DIR` environment override is
  now the first candidate in directives discovery (`config_loader.rs`), with
  intentional-empty semantics in `directives.rs` - an empty-but-set dir is a
  deliberate "no directives" signal, not a fallback trigger. Docs updated
  (`docs/plugin/directives.md`, `docs/config/aphrodite-toml.md`,
  `docs/agent-feedback.md`).
- **Feature (hooks):** branch-aware git hooks - `post-checkout` reads the
  submodule's configured branch from `.gitmodules` instead of hardcoding
  `Current`, `bump-submodule-gitlink.sh` gained the `unset GIT_DIR
GIT_WORK_TREE` fix so it can never hijack parent-repo operations, plus
  `post-commit`/`post-merge` submodule-sync hooks and the `pre-commit`
  submodule-pin guard.
- **Feature (benchmarking):** `Maintain/scripts/bench/benchmark-eval.py`
  overhauled and a new `benchmark-report.py` added - per-corpus compression
  ratio, median/p95 latency (measured from the real binary when available,
  explicit SKIPPED otherwise), per-content-type breakdown, and a
  machine-readable JSON summary. New Rust `bench_05_type_coverage` example
  classifies and compresses a representative sample of every content type.
- **Feature (plugin install):** `_ensure_binaries` auto-download with
  `APHRODITE_NO_AUTO_DOWNLOAD` opt-out; `download.sh` switched from `xxd` to a
  POSIX `od` magic check; silent proxy failures now capture stderr and print an
  API-key hint (`_tail_log`); `plugin.yaml` `install_message` documents the LLM
  provider setup.
- **Fix (plugin, Windows):** reuse the running proxy pair and share dylib
  state across multi-home loads (`fc52859`); side-effect-free Windows PID
  probe (no `TerminateProcess`) with `argtypes` + defensive catch (`7bba3bb`);
  dylib candidate resolution with a depth guard for shallow paths (`e2330b2`);
  `_process_state` holder and `_proxy_healthy` health probe with
  `ProxyHandler({})` bypass + `status == healthy` body validation (PRs #7/#8).
- **Fix (plugin, hotreload):** dead-PID copy reaping and a
  `~/.hermes/aphrodite/hotreload` location outside the plugin tree (feedback-3
  fix from 1.4.0, hardened further with prefix-contract tests); hotreload test
  prefix now uses the basename of the dylib path.
- **Chore (deps):** `dirs` 6.0.0 → 7.0.0, `s2` 0.1.0 → 0.2.0, GitHub Actions
  `astral-sh/setup-uv` 9.0.0 → 10.1.0 and `softprops/action-gh-release`
  3.0.2 → 3.0.3; `high_entropy_threshold` removed from GitGuardian config.
- **Docs/skills:** README expanded (+273 lines: compression details, plugin
  docs, benchmark output descriptions); new `aphrodite-branch-release-flow`
  and `aphrodite-tool-testing` skills; `aphrodite-release-workflow`,
  `aphrodite-hook-reference`, `aphrodite-operations`,
  `aphrodite-development-lessons`, `aphrodite-benchmarking`,
  `aphrodite-cargo-upgrade`, and `aphrodite-auto-expand-testing` skills
  refreshed; `crates/aphrodite/templates/__init__.py` (+483) updated.

No CCR engine/compression changes beyond the plugin hardening above; the
crate `name`s are unchanged, only the normal release bump
(binary `1.4.2 → 1.4.3`, plugin `2.1.2 → 2.1.3`).

## v1.4.2 - Exclude experimental `s2` from the release workspace (cgmath advisory) (2026-08-15)

A corrective release over v1.4.1 that stops the experimental `s2` crates from
breaking CI's dependency-advisory gate:

- **Fix (CI/audit):** `s2` (`crates/s2-probe`, `crates/s2-navigate`) was a
  workspace member and a hard, unconditional dependency of `aphrodite`
  (`s2 = "0.1.0"`), so the release workspace transitively pulled in
  `cgmath 0.18.0`, which carries RUSTSEC-2026-0196 (unmaintained, "no safe
  upgrade"). This failed the `cargo audit`/`cargo-deny` gate in `Check.yml`.
    - `s2` is now an **optional** dependency of `aphrodite`, gated behind the
      (still-disabled) `navigation` feature - it is no longer pulled into the
      default/proxy build.
    - `crates/s2-probe` and `crates/s2-navigate` are moved from
      `workspace.members` to `workspace.exclude`, so they are not built or
      audited as part of the release workspace (they remain in the repo as
      experimental code).
    - `cargo build -p aphrodite` is clean and `cgmath` is absent from the resolved
      dependency graph.

No CCR engine/compression changes, no shipped-code changes beyond the `s2`
exclusion, and no crate `name`/`version` changes beyond the normal release
bump (binary `1.4.1 → 1.4.2`, plugin `2.1.1 → 2.1.2`).

## v1.4.1 - Release-tooling fixes (clippy build break + headroom crate-name rename misses) (2026-08-15)

A corrective release over v1.4.0 that fixes two issues found after tagging:

- **Fix (build):** `crates/aphrodite/src/config_loader.rs` chained
  `bin_relative.into_iter()` where `bin_relative` is already an `Option`
  (which implements `IntoIterator`). Under CI's `clippy -D warnings` this
  tripped `clippy::useless_conversion` and failed the release build. Removed
  the redundant `.into_iter()`.
- **Fix (release tooling):** corrected every leftover reference to the
  headroom core crate by its wrong bare name `aphrodite-headroom` to the
  actual published name `aphrodite-headroom-core`:
    - `.github/workflows/Publish.yml` - the `Publish-Headroom-Core` job's
      `cargo publish -p aphrodite-headroom`, crates.io index URL, check step,
      job name, and comments (this would have broken the crates.io publish).
    - `deny.toml` comment, `Maintain/CHANGELOG.md` package-name references,
      `references/headroom-publish.md`, and
      `skills/aphrodite-release-workflow/{SKILL.md,references/headroom-publish.md}`.
      No crate `name`/version changed; the vendored `vendor/headroom` manifests
      already used `aphrodite-headroom-core` correctly.

## v1.4.0 - Packaging, runtime-cache, and config-default fixes from 1.3.9 feedback (2026-08-15)

Addressing the issues reported against the official Aphrodite 1.3.9 Linux
x86_64 proxy and Hermes dylib. No CCR engine/compression changes - this is a
packaging, lifecycle, and configuration-defaults release.

### Fixed

- **Malformed `BINARY_VERSION` (feedback #1).** The committed file contained a
  stray `1|1.3.9` line-number artifact that `download.sh` reads verbatim, which
  produced an invalid release URL and broke the normal update path. It now holds
  exactly `1.3.9`, and `download.sh` validates the version against a strict
  pattern (`^[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.]+)?$`) before downloading,
  rejecting malformed values such as `1|1.3.9`.
- **Broken absolute `directives` symlink (feedback #2).** The plugin repository
  shipped `directives -> <repo>/directives` (a developer-local
  macOS path that was broken on other machines) and caused `hermes plugins doctor`
  to fail. It is now a real, portable `directives/` directory committed in the
  plugin repo. The directive loader was also moved under the Aphrodite namespace
  (`~/.hermes/aphrodite/directives` instead of bare `~/.hermes/directives`) so
  Aphrodite never collides with other tools' files; missing/unreadable dirs fall
  back to the binary-baked built-in directives.
- **Unbounded `.hotreload` accumulation (feedback #3).** Hot-reload dylib copies
  previously lived inside the plugin source tree and were only cleaned within the
  same process, so copies left by terminated Hermes processes grew to ~19 GB and
  broke `hermes plugins doctor` (ENOSPC). Copies now live in
  `~/.hermes/aphrodite/hotreload` (outside the plugin tree, so plugin-doctor never
  stages them), dead-PID copies are reaped on startup, each process keeps only its
  newest generation, and an `atexit` sweep removes the current process's own copy.
- **Manifest/runtime registration mismatch (feedback #4).** `plugin.yaml`
  declared `pre_tool_call` as a hook but it was missing from `provides_hooks`
  (now added), and declared `aphrodite_navigate` as a tool even though the released
  dylib does not register it (the `navigation` feature is currently unbuildable) -
  so `aphrodite_navigate` was removed from `provides_tools` to match the runtime.
- **Hook-only config failed to start the proxy (feedback #5).** A configuration
  that enables only in-process CCR hooks and omits `[proxies]` failed with
  `missing field 'proxies'`. `MultiConfig.proxies` now defaults to an empty list
  when the table is absent, so hook-only setups parse cleanly.

### Chore

- Added a Python regression test (`plugins/aphrodite/tests/test_hotreload_cleanup.py`)
  that simulates multiple terminated processes and verifies bounded storage growth.
- Regenerated the embedded plugin shim template to stay in sync with the live
  `__init__.py`.

## v1.3.9 - Fix packaged crate missing built-in directive files (2026-08-14)

_This is a critical packaging fix for v1.3.8. v1.3.8 published to crates.io but
was **uninstallable**: `cargo install aphrodite` failed to compile because the
`src/builtin_directives/*.md` files (embedded into the binary via `include_str!`
in `src/directives.rs`) were stripped from the published tarball._

### Fixed

- **Published crate missing `src/builtin_directives/*.md`.** `crates/aphrodite/Cargo.toml`
  had `exclude = [..., "*.md", ...]`. Cargo applies `exclude` at **publish time**,
  and `"*.md"` is recursive - so it removed `focus.md`, `foresight.md`,
  `ccr-handling.md`, `cleanup.md`, `explore.md`, and `lazy.md` from the crates.io
  package. The local checkout still had them, so `cargo build`/`cargo test` passed
  here and CI's `Test` job passed - but `cargo install` downloads the tarball
  without them and `include_str!("builtin_directives/focus.md")` failed at compile
  time. Fixes:
    - Removed `*.md` from `exclude` (kept `examples/`, `tests/`, `benches/`,
      `.hermes/`, `.plans/`). `src/` now ships by default, including the
      directive `.md` files.
    - **Do NOT use `package.include`** to force the `.md` files in: when both
      `include` and `exclude` are set, cargo _ignores `exclude`_ and packages
      **only** what `include` lists - which drops `src/lib.rs`/`src/main.rs` and
      yields `error: no targets specified in the manifest`. (`exclude`-only is the
      correct mechanism.)
    - Added a **packaging guard** to `Publish.yml`'s `Test` job that lists the
      tarball with `cargo package --list` and fails the build if any of the six
      `builtin_directives/*.md` files are absent - so this class of regression
      can never reach crates.io again.
    - **Durable in-crate regression test.** Added `crates/aphrodite/tests/packaging.rs`
      (runs under `cargo test -p aphrodite`). It shells out to `cargo package
--list`, parses every `include_str!` target in `src/directives.rs`, and
      asserts each is present in the actual tarball - plus asserts
      `src/lib.rs`/`src/main.rs` ship (catches the `include = [...]`-drops-targets
      failure mode too). A `build.rs` was rejected for this: it runs against the
      checkout (files present) and is skipped under `cargo publish --no-verify`,
      so it cannot observe the packaged tarball. Verified: the test FAILS when
      `*.md` is re-added to `exclude`, passes on the fixed manifest.

> Note: crates.io versions are immutable, so v1.3.8 stays as-is (broken). This
> v1.3.9 supersedes it as the working release. `cargo install aphrodite` now
> succeeds. `aphrodite-hermes@1.3.8` is unaffected (it does not embed those
> files) and needs no replacement.

## v1.3.8 - Tool Schema Self-Documentation + Lazy Directive + Release Channel Fix (2026-08-14)

_This release consolidates everything between v1.3.7 and Current: the tool-schema
self-documentation work, the built-in/lazy directives, and a fix to the release
pipeline that had left v1.3.8 unpublished on crates.io. Previously v1.3.8 was
built and released on GitHub but the publish step never ran on tag push, so
crates.io stayed at v1.3.7 while the tree advanced to v1.3.9. This release
re-releases the collapsed v1.3.8 with full crates.io publishing restored._

### Fixed

- **Release pipeline never published to crates.io on tag push.** `Publish.yml`
  gated every `cargo publish` step on `workflow_dispatch` + `publish_crates`,
  but the release-script path creates `Aphrodite/v*` tags - so the publish
  steps were always skipped on the real release trigger. The condition now also
  fires on `refs/tags/Aphrodite/`, so a tag push builds artifacts AND publishes
  `aphrodite-headroom-core` → `aphrodite` → `aphrodite-hermes` in dependency
  order. (This is the root cause that left v1.3.8 missing from crates.io.)
- **`aphrodite setup` required an API key.** The top-level `Cli.api_key` was a
  required `String`, so clap demanded `--api-key` for _every_ invocation -
  including `aphrodite setup`, which has its own optional `api_key`. The field
  is now optional at parse time (`default_value = ""`); the proxy path still
  enforces a key at launch with a clear error. `setup` now runs without a key.
- **`tool_describe` returned near-useless records for every aphrodite tool.**
  Hermes' `tool_describe` is a verbatim passthrough of the registered
  `{name, description, parameters}` - it adds nothing. Aphrodite was registering
  one-line descriptions and, for eight of the thirteen tools, a literally empty
  `"properties": {}`, so an agent asking what `aphrodite_stats` does got back a
  sentence and no return shape, and an agent asking about `aphrodite_retrieve`
  got no parameter names at all. Every schema in
  `crates/aphrodite-hermes/src/schemas.rs` is rewritten:
    - Each `description` now documents the tool's **return shape** inline
      (`Returns {found, source, content}`, etc.). It has to live in the
      description - a top-level `returns` key is dropped by `tool_describe` AND
      spliced into the OpenAI `function` object by `registry.get_definitions()`,
      where strict providers reject unknown fields.
    - Every parameter carries a `type`, a description, and where applicable
      `enum`, `default`, `pattern`, `minItems` / `minLength` constraints.
    - Every tool declares `additionalProperties: false` - the only thing that
      stops a model inventing arguments for an argument-less tool.
    - First sentences are held under 60 characters, because the deferred-tool
      catalog listing (`tool_search._short_desc`) shows only the first sentence,
      clipped to 60 chars, and silently ellipsizes anything longer.
- **README `/health` example version never bumped.** The release script's sed
  and its stale-string guard were both anchored on `v$CURRENT`, while the
  example prints a bare `"version":"1.3.7"` with no `v` - so the sed skipped
  it and the guard failed to notice. Both now handle the bare form.
- **`aphrodite-headroom-core` dependency pin was stale** (`0.1.1` while the
  vendored tree is `0.1.2`, the version actually published to crates.io).
  Pin corrected to `0.1.2` so `cargo publish` resolves without a --force.

### Added

- **`lazy` built-in directive** - a new shipped directive (`builtin_directives/lazy.md`)
  that teaches defer-until-needed execution: one concrete deliverable per turn, no
  speculative pre-read/pre-fetch/directive-stacking, minimum tools to make progress,
  and lazy loading of heavier behavior only when a later turn proves it's needed.
  Registered in `builtin_directives()` so it ships baked into the binary (6 built-ins
  now: `focus`, `foresight`, `ccr-handling`, `cleanup`, `explore`, `lazy`).
- **`load` action on `aphrodite_directive`** - lazy, on-demand activation of a
  directive from the available set. Returns a distinct `{loaded, active}` shape and
  **errors on an unknown name** (unlike `add`, which is silent). Idempotent when the
  directive is already active. Wired through all three entry points: core
  `aphrodite_directive` FFI, `aphrodite_dispatch`'s `"directive"` arm, and the
  Hermes bridge tool - all delegate to `directives::handle_action`, so the action set
  and error shape are identical everywhere. Use it as `aphrodite_directive("load", "explore")`.
- **`lazy` seeded as a default active directive** (alongside `focus` + `foresight`)
  when no `[directives] active` is configured and no on-disk `directives/` dir exists,
  so a fresh session starts in defer-until-needed mode rather than over-eagerly stacking
  directives before any turn demonstrates the need.
- **First-turn session injection + adapted CCR-handling directive** - a
  `ccr-handling` built-in directive teaches the model to retrieve every
  `<<<CCR:hash|type|size>>>` marker before any other action.
- **Built-in directives for CCR handling, cleanup, explore, focus, foresight**
  shipped as `.md` files in `builtin_directives/` and registered in
  `builtin_directives()`.
- **Lazy evaluation for CCR markers** - markers are now evaluated
  defer-until-needed with deferred retrieval, reducing wasted expansion of
  markers the model never touches.
- **Schema regression tests** (`schemas.rs`, 4 new): well-formedness across
  every tool (type/description per parameter, `additionalProperties: false`,
  no unsupported top-level keys, `required` names that actually exist in
  `properties`), the 60-char catalog-listing budget, `get_schema` round-trip,
  and a schema↔dispatch drift guard that fails if a schema advertises a tool
  with no handler.
- **`Maintain/scripts/verify_tool_schemas.py`** - loads the built dylib over
  its real C ABI and prints exactly what Hermes sees at registration and what
  `tool_describe` returns per tool.
- **`docs/agent-feedback.md`** + documented built-in directive fallback.

### Changed

- `aphrodite_directive` tool schema: `action` enum now `list|swap|add|load|remove|reset`;
  description and the `name` parameter note document `load` and `lazy`.
- Default active set in `config_loader` seeds `focus` + `foresight` + `lazy`.
- `skills/aphrodite-release-workflow` (→ v1.4.0) - the version-sync section
  documented binary `1.0.4` / plugin `2.0.1` against a reality of `1.3.7` /
  `2.0.8`. Rewritten to reference the live files as the source of truth, with
  `BINARY_VERSION`, `package.json` and both README badges added to the
  location list.
- `docs/tool-relay/tools.md` - notes that schema detail is now authoritative
  in `schemas.rs`, and that the optional `navigation` feature (a 14th tool,
  `aphrodite_navigate`) does not currently build.

### Fixed (tests)

- `test_loaded_builtins_contains_all_five` → `..._all_six` (asserts the new `lazy`
  built-in). `handle_action` tests cover the `load` action (success, idempotency,
  unknown-name error) and the unknown-action error string.

### Known issues

- **The `navigation` feature does not compile.** `8e9a8c3` removed the
  unpublishable `s2-navigate` dependency but left the
  `cfg(feature = "navigation")` gates in `flow.rs` / `lib.rs` behind, so
  `--features navigation` fails on an unresolved `s2_navigate` import. The
  feature is now _declared_ in both `Cargo.toml`s - without a declaration,
  `unexpected_cfg_condition` fires on those gates and hard-fails CI's
  `-D warnings`. Restoring the dependency (or deleting the gates) is still
  outstanding.

## v1.3.6 - Preview Pipe Sanitization Fix (2026-07-24)

### Fixed

- **`|` → `-` sanitization removed from CCR previews** - the `ccr_marker` function
  was replacing all pipe characters in preview strings with hyphens to prevent
  confusion with the outer `<<<CCR:hash|type|size>>>` format. Since the marker
  line is always on its own line, there is no collision risk. The pipe is a
  deliberate visual separator in enriched previews (`[ls:29 files 4 dirs | .rs×18]`,
  `[git:2M 2A | src/x.rs]`, `[test:220 pass | 0.31s]`), and replacing it with a
  hyphen made the preview grammar harder to parse. The `extract_hashes` regex
  already rejects non-hex hash tokens, so literal marker-shaped text in content
  remains correctly filtered.

## v1.3.5 - S2 Context Navigation & Delta Catalog (2026-07-22)

### Added

- **S2 context navigation** (`aphrodite_navigate` tool) - zoomable hierarchical
  context index with navigation state fields, feature-gated behind optional
  `navigation` feature.
- **s2-navigate crate** - S2 context navigation library with aphrodite bridge.
- **Conversational benchmark suite** with multi-scenario simulation.

### Fixed

- **Delta-only file listing in catalog_summary** (04-F4) - files are now emitted
  delta-only like markers, instead of re-emitting the full list every turn.
- **Double catalog_summary call removed** (04-F3) - `pre_llm_call` no longer
  calls catalog_summary twice, fixing delta tracking skip every other turn.
- **Navigation feature-gated** behind optional `navigation` feature to avoid
  pulling S2 deps when unused.

## v1.3.4 - Preview Intelligence & Release Hardening (2026-07-14)

### Added

- **High-intelligibility previews for common tool outputs** - an Aphrodite-side
  semantic detector recognizes shapes the vendored classifier flattens to
  generic `text`/`log`, emitting decision-grade one-liners so the agent
  retrieves far less often: git status `[git:2M 2A 1D 3?? | path path +N more]`,
  test runs `[test:220 pass 0 fail 1 ignored | 0.31s]` (names first failure),
  grep `[grep:4 hits in 3 files | src/x.rs:12]`, git log, directory listings,
  enriched build (first error inline) and diff (first changed files). Default on
  both the proxy and Hermes hook/FFI paths, byte-identical across the two.
- **Benchmark suite expanded** to 84 checks across 4 benches; pathological-input
  coverage (UTF-8 boundary / interior-NUL / literal marker-shaped content).
- **Dylib checksum verification** in `aphrodite setup` (SHA-256 before install).

### Fixed

- **Preview doubling bug** - a marker preview could render as
  `[text:[text:53L 1913B]]` when an already-self-describing preview was
  re-wrapped in `render_marker`; now emitted exactly once (regression-tested).
- Release scripts use pattern-based `sed` for version bumps to avoid stale-string
  drift; SSE detection extracted into a dedicated, integration-tested function.

### Benchmarks (measured 2026-07-14)

- Standard corpus (20 samples, 106 KB): **132.82× overall**, 3×-610× per type,
  9-40 ms end-to-end round-trips, 20/20 retrieve OK.
- Retrieve 17/17 (byte-exact incl. 260 KB + concurrent storms); adaptive-EMA
  threshold 7/7; 307 crate tests + 849 vendored headroom-core.

## v1.3.3 - Self-Bootstrapping Setup & FFI Hardening (2026-07-14)

### Added

- `aphrodite setup` downloads missing dylibs from the matching GitHub Release
  when the local search exhausts all paths - makes
  `cargo install aphrodite && aphrodite setup` work without a source checkout.
- `/ccr/create` now feeds the compression-ratio EMA (same auto-tune loop as the
  Chat Completions path).

### Fixed

- Dylib hot-reload cache staleness - each load copies to a unique temp path so
  the macOS dynamic linker cannot serve a stale image after rebuild.
- FFI panic-guard sweep - remaining bare `extern "C"` functions wrapped so a
  panic cannot abort the host process across the boundary.

### Chore

- Benchmarks relocated into `crates/aphrodite/examples/`; docs synced;
  Headroom fork advanced (87-commit upstream sync).

## v1.3.2 - Correctness Sweep: Compression Losslessness, Proxy Security, Release Channel (2026-07-14)

### Summary

The largest correctness pass since the Rust migration. A fresh full-repo
re-analysis (v2 plan corpus) turned up real regressions left by earlier
work in this same version - most notably that the Hermes JSON-unwrap fix
from v1.3.0 never actually reached the live hook path Hermes calls on every
tool result, and that compressing a Hermes wrapper destroyed the original
bytes permanently. Both are fixed. Also closes a real security gap
(unauthenticated management APIs), a correctness bug that broke every
OpenAI-tools client through the proxy, and an SSE bug that silently killed
long-running streams mid-answer.

**Why 1.3.2, not 1.3.1**: `crates.io` already had `aphrodite`/`aphrodite-hermes`
1.3.1 published (2026-07-13, before any of this entry's fixes existed) -
crate versions are immutable once published, so this work ships as 1.3.2
instead. A GitHub tag `Aphrodite/v1.3.1` was created moments before this was
discovered and does contain this entry's fixes (its binaries are real and
fine to use) - but do not treat "v1.3.1" as a single consistent artifact
across GitHub and crates.io; `v1.3.2` is the first version where both
release channels agree.

### Fixed - Compression pipeline

- **Hermes JSON-unwrap regression on the live hook path** - `8f138c1` (v1.3.0)
  moved wrapper-unwrapping into `aphrodite-hermes`'s `compress_into()`, reached
  only by the explicit `aphrodite_compress`/`aphrodite_test` tools - but the
  hook Hermes actually fires on _every_ tool result
  (`aphrodite_hermes_call_hook("transform_tool_result", ...)`) called core's
  `hooks::transform_tool_result` directly, which has zero unwrapping. The
  "previews show `[json:1items 1L]`" symptom the v1.3.0 fixes chased was only
  ever fixed for the rarely-called explicit tool. `hooks::transform_tool_result`/
  `transform_terminal_output` gained classified variants that accept an
  optional `(content, type)` hint; the bridge computes that hint via
  `unwrap_hermes_result` and passes it through, keeping the core crate
  agent-agnostic.
- **Lossy compression on Hermes wrappers** - `compress_into` stored the
  _extracted_ content under `hash(extracted)`, discarding the original. A
  failed command's `exit_code`/`error` fields were unrecoverable after
  compression, and caller JSON that merely matched a wrapper shape (e.g.
  `{"content":"hi","id":42}`) got permanently collapsed to one field. Both
  hook and tool paths now hash and store the ORIGINAL content always;
  `unwrap_hermes_result`'s output is used only for classification and preview.
- **Empty-`output` terminal wrapper aborted extraction entirely** - a failed
  command with empty stdout (`{"output":"","exit_code":1,"error":"..."}`) is
  exactly the case where the error string _is_ the payload; it now falls
  through to the error/success branches instead of returning `None`.
- Added a 15-case table-driven regression suite for `unwrap_hermes_result` -
  this ~100-line heuristic had been rewritten three times with zero tests.

### Fixed - Proxy correctness & security

- **`tool_calls[].function.arguments` mangling** - the proxy compressed large
  tool-call arguments into a CCR marker string, which a real OpenAI-tools
  client (no Aphrodite plugin) can't parse as JSON, breaking every tool call
  it makes. `function.arguments` is client-executable JSON, not model-facing
  prose - it's never compressed now; `message.content` remains the
  legitimate target.
- **Bearer-token auth on management routes** - `/stats`, `/stats/db`,
  `/history`, `/retrieve`, `/ccr/*`, `/reload`, `/tool/relay`, `/version`,
  `/health/upstream` now require `Authorization: Bearer <token>` when
  `APHRODITE_MGMT_TOKEN` is set (unset = unchanged back-compat behavior, with
  a one-time startup warning). Closes a cross-site-write gap: a hostile local
  page could previously issue a CORS "simple request" that lands as a write
  (seed CCR entries, evict markers via `/reload`) even though it can't read
  the reply. `/health` and `/metrics` stay unauthenticated (health checks,
  Prometheus scrapers); the LLM-proxying route is unaffected.
- **SSE streams cut off mid-answer past the configured timeout** - reqwest's
  client-level `.timeout()` bounds the whole request including the response
  body stream, not just headers. A `"stream": true` request now goes out on a
  separate client with no total timeout (relying on `connect_timeout` +
  `tcp_keepalive` for hang protection instead), so a legitimately slow but
  progressing stream is never severed.
- SSE responses now count bytes into `response_body_bytes` and a new
  `sse_stream_errors` counter observes mid-stream chunk errors - previously
  a stream that died mid-flight recorded a 200 with zero signal anywhere.
- Upstream transport-error bodies (which can embed the upstream URL/host via
  `reqwest::Error`'s `Display`) are now a generic `"upstream request failed"`
  to the client; the detail is still recorded server-side in
  `record_error`/`/stats.last_errors`.
- **DNS-rebinding gap**: an empty/unparseable `Host` header was waved through
  the loopback check instead of rejected - closed; every real caller here
  (curl, the Hermes plugin) already sends `Host`, so there's no legitimate
  case to exempt.
- **`/retrieve` dropped the trailing newline** on full-document retrieval
  (`str::lines()` discards it, `join("\n")` never restored it) - a stored
  file ending in `\n` (nearly every source file) came back one byte short,
  breaking the content-addressing round-trip. Fixed; also added a
  `truncated: bool` field to the response so a client can detect a
  windowed/capped result without parsing the `[lines a-b/total]` header.

### Added - Directives, wired end-to-end

- The Conversational Directives feature (shipped dark in v1.2.3 - no schema,
  no dispatch arm, no bridge wiring) is now reachable from Hermes:
  `aphrodite_directive` is a registered schema + dispatchable tool in the
  bridge, and the bridge's `pre_llm_call` arm actually injects active
  directives' text into the context Hermes reads (previously it only ever
  injected the catalog summary).
- Directive loading no longer gated on `active` being non-empty - the
  shipped template default is `active = []`, so a cold start could never
  discover directives to `add`/`swap` into. Directories now load
  unconditionally when present; `active` only seeds what starts active.
- Directive injection now carries each active directive's full body (minus
  leading `#` markers), not just its first line (a markdown title) - the
  actual behavioral bullets never reached the model before.
- Deduplicated ~90 lines of copy-pasted directive-action logic between the
  core C-ABI `aphrodite_directive` export and `aphrodite_dispatch`'s
  `"directive"` arm into one `directives::handle_action`.

### Fixed - macOS install/setup

- Consolidated every macOS artifact copy (binary, dylib, dev-build fallback)
  through one `install_macos_artifact` helper. Fixes three related bugs:
  a _failed_ (non-zero exit) `ditto` was treated as success (only a spawn
  failure was checked), so the `fs::copy` fallback never ran; the
  `target/release` dev-build fallback path skipped the Gatekeeper treatment
  entirely, reproducing the SIGKILL bug on the most common dev workflow;
  and `install_name_tool`/`xattr` failures were silently swallowed with
  `let _ = ...`, so a machine missing Xcode Command Line Tools got the
  SIGKILL bug back with zero diagnostic. All three now `eprintln!` a
  specific warning, and dylibs get an explicit ad-hoc `codesign -f -s -`
  re-sign step.

### Changed - Submodule workflow

- Local checkouts now always float `plugins/aphrodite`, `vendor/headroom`,
  and `vendor/rtk` to their `Current` branch tip on every checkout/merge,
  auto-committing the resulting pin bump (pathspec-scoped - never sweeps up
  unrelated staged work). Previously `git submodule update` reset to
  whatever SHA happened to be pinned, which could silently sit behind
  `Current` for a long time. A fresh clone's plain `git submodule update
--init --recursive` now lands close to `Current`'s tip too, since the pin
  stays continuously synced rather than only moving via an explicit release
  action.
- Safety preserved from the prior dirty-guard design: a submodule with
  uncommitted changes, or with local commits not yet pushed to its tracking
  branch (checked via `merge-base` ancestry, not just `git status`), is
  skipped and reported rather than force-reset.
- Fixed a remote-resolution bug found while building this: `vendor/rtk`'s
  `origin` remote is the upstream `rtk-ai/rtk` repo (no `Current` branch
  there at all) - the fork actually tracked is under a remote named
  `Source`. The sync now resolves the fetch remote by matching
  `.gitmodules`' configured `url`, not by assuming `origin`.

### Fixed - Documentation accuracy

- Corrected every stale count found against the real built artifacts: tool
  count (12→13, `aphrodite_directive` was missing everywhere), C-ABI export
  count (22→25), content-classifier type count (28→26, matching the
  canonical registry in `docs/ccr/content-types.md`), hook count (a
  long-stale "14 hooks" in two READMEs, actual is 5), skill count (a
  stale "14 bundled skills", actual is 9), Prometheus metric count (31→28,
  and the metrics doc's own listing was completely out of sync with the
  real `/metrics` output - wrong names, missing the `+Inf` bucket relabel).
  Also removed a "zstd decompression" doc section describing dead code
  already removed from `/retrieve` in an earlier pass.
- Fixed two schema-text bugs found in the same pass: `aphrodite_test`'s
  schema advertised a "matrix" mode that never existed (the handler only
  ever branches on `quick` vs everything-else); `aphrodite_rebuild`'s schema
  claimed it "rebuilds from source and installs" - it's a report-only
  handler that can't safely rebuild itself mid-session.

## v1.3.0 - Hermes Wrapper-Unwrap Fix, cargo install Support (2026-07-13)

_(Consolidates unreleased intermediate bumps 1.2.7-1.2.9, none separately
tagged or published.)_

### Summary

Fixes the "tool results not expanding properly" bug: every Hermes tool wraps
its result in a JSON envelope, and Aphrodite was compressing that wrapper
whole - so markers pointed at JSON scaffolding instead of the real content.
(v1.3.2 found and closed the gap where this fix didn't reach the live hook
path - see above.)

### Changed

- Extracted real content from Hermes tool-result JSON wrappers
  (`crates/aphrodite/src/hooks.rs`) - detects the envelope every Hermes tool
  wraps its result in and compresses the meaningful content inside with
  proper re-classification, instead of compressing the wrapper whole.
- Wired the extraction into the actual `aphrodite_compress` path
  (`compress_into()` in the bridge crate) - the initial fix never fired for
  tool-driven compression.
- Consolidated unwrapping into the `aphrodite-hermes` bridge exclusively,
  reverting the core-crate copy - core `aphrodite` stays agent-agnostic;
  `unwrap_hermes_result()` handles terminal output, patch diffs,
  error/success messages, search results, file reads, and generic Hermes
  result fields.
- Improved classification: terminal build output now detects
  `Compiling`/`Finished` → `build_output`, `error[E...]` → `build_error`;
  search results render as grep-style hit previews.
- `aphrodite setup` uses `ditto` on macOS instead of bare `fs::copy` -
  strips extended attributes (code signature, quarantine, provenance) by
  default, with `fs::copy` + `xattr -c` as fallback when `ditto` is
  unavailable. Completes the v1.2.5 Gatekeeper work.
- Added `cargo install aphrodite-hermes` support: a helper binary so the
  crate has an installable `[[bin]]` target (a bare library crate can't be
  `cargo install`ed). Its messaging was corrected in v1.3.2 once it became
  clear `cargo install` cannot distribute the cdylib itself, only this
  helper.
- `.gitguardian.yaml` migrated to the current config format.
- Fixed a non-functional secret-content scanner in
  `check-no-runtime-state.sh` (it only ever grepped filenames, never file
  contents), and wired `.githooks/pre-commit` to actually invoke that guard
  script (it previously only ran `ggshield`, via `exec`, silently skipping
  the repo's own check entirely).
- Fixed a dead `.gitignore` re-inclusion rule for `.hermes/` (a leading
  `./` prefix is invalid gitignore syntax and never matched).

## v1.2.6 - CHANGELOG Backfill, Docs Sync (2026-07-13)

### Summary

Documentation-and-bookkeeping release: backfills the CHANGELOG entries for
v1.2.3 and v1.2.5, and syncs version/doc references across the tree. No
runtime code changes.

### Changed

- CHANGELOG backfill for v1.2.3 (Conversational Directives System, CRLF
  fix, accumulated refactors) and v1.2.5 (macOS Gatekeeper fix).
- Docs/version sync across `README.md`, `crates/aphrodite-hermes/README.md`,
  and the `docs/` tree.

## v1.2.5 - macOS Gatekeeper Fix (2026-07-13)

### Fixed

- **`hermes --tui` SIGKILL on macOS** - two root causes fixed in `aphrodite setup`:
    1. Dylib install names pointed to `target/release/deps/` (stale build paths). macOS
       dynamic linker killed the process when loading from a copied location. Fixed by
       running `install_name_tool -id @rpath/<name>.dylib` after every dylib copy.
    2. Extended attributes (code signature, quarantine) preserved by `fs::copy`.
       macOS Gatekeeper validated these at the source path and killed the process
       when run from the install location. Fixed by running `xattr -c` after every
       binary and dylib copy.

- **Re-run install without `--force`**: `aphrodite setup` no longer blocks when
  the target binary already exists. Binaries and dylibs are always overwritten;
  config is preserved unless `--force` is passed.

- **Dylibs always overwritten on re-run**: removed `dest.exists()` skip in
  `copy_dylibs()` - stale dylibs with wrong install names were never replaced.

## v1.2.3 - Conversational Directives System (2026-07-13)

### Added

- **Conversational Directives System** - lightweight `.md`-based behavioral context
  injected into the LLM via `pre_llm_call`. Directives are short instruction files
  that live between file compression and the LLM's context - never compressed,
  never needing retrieval.
    - `directives/*.md` - 4 built-in directives: `focus`, `explore`, `cleanup`, `foresight`
    - `[directives]` TOML section with `active = [...]`
    - `aphrodite_directive(action, name)` C-ABI tool - `list`, `swap`, `add`, `remove`, `reset`
    - Configurable per user/profile; swappable mid-conversation

### Fixed

- **CRLF line endings** in `download.sh`, `plugin.yaml`, `BINARY_VERSION` -
  caused bash syntax errors on macOS/Linux

### Refactored (accumulated from pre-release commits)

- Feature-gated proxy modules: `#[cfg(feature = "proxy")]` on `config`, `proxy`,
  `retrieve`, `setup` - cdylib no longer links axum/tokio/reqwest unnecessarily
- Removed 7 unused dependencies (tower, tracing-appender, futures-util, http,
  http-body-util, hyper, zstd)
- Deleted `center.rs` (zero callers), `generate_summary` (dead code)
- Extracted `preview.rs` module from lib.rs: `detect_type`, `build_preview`
- Replaced inline catalog JSON with `catalog::build_catalog`
- Renamed proxy duplicate functions: `proxy_detect_content_type`,
  `proxy_build_preview`, `proxy_format_ccr_output`
- Converted `SetupError` to `#[derive(thiserror::Error)]`
- **SSE streaming** - `text/event-stream` responses forwarded chunk-by-chunk;
  64 MB buffer cap for non-streaming bodies
- `.githooks/pre-commit` with ggshield secret scanning
- `Maintain/scripts/ops/check-no-runtime-state.sh` repo-guard script

### Docs

- Fixed stale numeric claims (145-line, 14 hooks, 3 levels → 5)
- Status lines added to `.hermes/plans/` design documents
- Prefetch wording updated to reflect synchronous semantics
- Skill metadata cleanup: removed v0.8.43 markers, 6→28 content types

## v1.2.2 - crates.io Publish + Doc Sync (2026-07-13)

### Published

- **First crates.io publish** - all three crates published in dependency order:
  `aphrodite-headroom-core` (0.1.1) → `aphrodite` (1.2.2) → `aphrodite-hermes` (1.2.2)
- `aphrodite` publish required moving the `include_str!("../../../plugins/aphrodite/__init__.py")`
  into the crate's `templates/` directory so `cargo publish` could package it
- Fixed `aphrodite`'s headroom-core version pin from `0.1.0` → `0.1.1` to match the published crate
- Plugin submodule bumped from `v2.0.5` → `v2.0.6`; sync commit fixed after the release pipeline ran
  script's `git update-index --cacheinfo` failed silently

### Benchmarks (headroom-core, release profile, Apple M2 Max)

| Benchmark                      | Result      |
| :----------------------------- | :---------- |
| Auth classify (empty)          | 40.7 ns     |
| Auth classify (payg)           | 80.4 ns     |
| Auth classify (oauth_jwt)      | 122.8 ns    |
| Auth classify (subscription)   | 50.5 ns     |
| CCR put (ST, new keys)         | 453 ns      |
| CCR put (ST, overwrite)        | 42.9 ns     |
| CCR get (ST, hit)              | 119.4 ns    |
| CCR get (ST, miss)             | 38.3 ns     |
| CCR mixed MT (8t, Dashmap)     | 229 µs      |
| CCR mixed MT (8t, Mutex)       | 1.15 ms     |
| Tokenizer (small/medium/large) | 32-50 MiB/s |

### Verified

- `cargo test --workspace`: 1,089+ passed, 0 failed - this command runs both this project's own crates AND the vendored `vendor/headroom` submodule (part of the same Cargo workspace), so the combined figure is not solely a measure of this project's own correctness: 240 in `aphrodite`/`aphrodite-hermes` (the code this changelog actually describes) + 849 in the vendored `aphrodite-headroom-core`
- `cargo build --release -p aphrodite -p aphrodite-hermes`: clean (10.8s)
- GitHub Release `Aphrodite/v1.2.2` auto-created by CI with all 9 cross-platform assets
- All docs scanned and version badges synced to v1.2.2 / v2.0.6
- Classification claim updated: <0.1ms → 40-123 ns (benchmark-verified)
- Real-world savings example added: 216 KB → 12 markers, 54K→240 tokens (225×)

## v1.2.1 - Silent Startup Failures (2026-07-11)

### Fix

- **SQLite CCR directory auto-create** (`crates/aphrodite/src/proxy.rs`) - a
  missing `~/.hermes/aphrodite/` directory previously failed the token
  proxy's SQLite CCR store silently at startup while the cache proxy (in
  memory) kept running - a partial failure invisible to the plugin, which
  piped stderr to `/dev/null`. The binary now creates the parent directory
  before opening the DB.
- **Multi-instance port override finished** (`crates/aphrodite/src/config.rs`,
  `plugins/aphrodite/__init__.py`) - `APHRODITE_CACHE_PORT`/
  `APHRODITE_TOKEN_PORT` now actually override the TOML-configured listen
  ports end-to-end, letting multiple concurrent Hermes Agent instances each
  bind their own proxy pair without editing `aphrodite.toml`. The plugin's
  health check reads the same env vars (previously hardcoded to 9797/9798),
  and proxy startup stderr now logs to `~/.hermes/aphrodite/proxy-stderr.log`
  instead of vanishing.
- **Tracing subscriber initialized before config resolution**
  (`crates/aphrodite/src/main.rs`) - found while verifying the port-override
  fix above: `MultiConfig::resolve()` emits `tracing::info!`/`tracing::warn!`
  diagnostics (mode fallback, port-override application, malformed
  port-override warnings, timeout clamping), but the tracing subscriber
  wasn't registered until after `resolve()` ran, so every one of those
  diagnostics was silently dropped. A malformed `APHRODITE_CACHE_PORT` value
  fell back to the default port with zero log output - indistinguishable
  from not setting an override at all. Reordered startup so the subscriber
  is live before any config resolution happens.

### Verified

- `cargo test --workspace`: 849+ passed, 0 failed - includes the vendored `vendor/headroom` submodule's own test suite (part of the same Cargo workspace), not solely this project's `aphrodite`/`aphrodite-hermes` crates.
- Directly exercised both fixes against the built binary: deleted
  `~/.hermes/aphrodite/` and confirmed auto-create + both proxies healthy
  (twice, to confirm idempotency); ran two concurrent instances on default
  vs. custom ports simultaneously with zero collisions; confirmed a
  malformed port override now logs a `WARN` and a valid one logs an `INFO`
  (neither did before the tracing-order fix).
- Live end-to-end via `hermes -z` calling `aphrodite_test` (mode=full):
  3/3 roundtrip checks passed, both proxies healthy, `proxy-stderr.log`
  created and empty.

## v1.2.0 - Headroom Upstream Sync (2026-07-11)

### Headroom Fork Sync

`vendor/headroom` merged forward 313 upstream commits (`95b2333e` → `5e14b8c0`,
2026-06-21 to 2026-07-10), bringing in CCR/TLS/output-shaping improvements while
preserving every Aphrodite-specific customization. Full breakdown, including every
silent merge regression found and fixed, in
[`docs/HEADROOM-FORK-DIFF.md`](https://github.com/PlayForm/Aphrodite/tree/Development/docs/HEADROOM-FORK-DIFF.md#2026-07-11-merge-upstream-sync-to-5e14b8c0).

Highlights:

- CCR store TTL raised 300s → 1800s (session-scale); SQLite is now the default CCR
  backend (was in-memory) - survives proxy worker restarts.
- Additive `NODE_EXTRA_CA_CERTS` trust store (system roots + extra cert) instead of
  outright replacement; new `HEADROOM_TLS_STRICT` toggle for corporate TLS-inspection
  environments.
- Output token reduction (`HEADROOM_OUTPUT_SHAPER`): proxy-side verbosity steering +
  effort routing, learned-terseness mode, measured/estimated savings report.
- `SearchCompressorConfig.group_by_file` grouped output (`rg --heading` style).
- SmartCrusher `lossless_only` strict mode + `compaction_*` heuristic knobs;
  `factor_out_constants` now fully wired end-to-end.
- `headroom doctor`/`update`/`audit`/`output-savings` CLI subcommands restored.

### Fix

- Aphrodite's root `Cargo.toml` didn't request `serde_json/preserve_order`, so
  `headroom-core` built through this workspace (a path dependency, unified feature
  set) produced alphabetically-sorted JSON object keys instead of insertion order -
  silently diverging from the Python dict-repr semantics SmartCrusher's anchor
  matching relies on. Now matches `vendor/headroom`'s own workspace features.
- ~15 silent merge regressions in `vendor/headroom` found via systematic post-merge
  symbol-diffing against upstream: missing files still imported elsewhere, dropped
  functions/constants still referenced, features wired everywhere except their final
  consumption point, and stale test expectations left over from the fork's own
  earlier commits. Full list in the fork-diff doc linked above.

### Chore

- `plugins/aphrodite` submodule bumped to `2.0.5` (type-hint cleanup, dead code
  removal - no functional change).
- CI hardening: pinned `github-push-action` to a specific SHA, macOS x86_64 runner
  switched off the perpetually-queued `macos-13` host, crates.io publish pipeline now
  publishes `aphrodite-headroom-core` before `aphrodite`/`aphrodite-hermes`.
- `--allow-hidden` on `APHRODITE_API_KEY`/`APHRODITE_NOTIFY_KEY` CLI args so secrets
  never leak into process listings or crash logs.
- 16MB content-size guard added to the C ABI's `aphrodite_compress`/
  `aphrodite_transform`/`aphrodite_terminal`/`aphrodite_dispatch` entry points.

## v1.1.0 - Configurable Proxy Ports (2026-07-03)

### Multi-Agent Port Configuration

Resolves [#17](https://github.com/PlayForm/Aphrodite/issues/17) - running
multiple concurrent Hermes Agents on one machine no longer requires patching
and recompiling the source to avoid `:9797`/`:9798` port collisions:

- `aphrodite setup --cache-port <port> --token-port <port>` (or
  `APHRODITE_CACHE_PORT` / `APHRODITE_TOKEN_PORT` env vars) templates the
  generated `aphrodite.toml` and `plugin.yaml` with the chosen ports instead
  of hardcoding `9797`/`9798`.
- `aphrodite_hermes_proxy_health` (the C ABI health probe the Hermes plugin
  calls) now reads `APHRODITE_CACHE_PORT` / `APHRODITE_TOKEN_PORT` from the
  environment at call time instead of hardcoding the default ports, so
  liveness reporting stays accurate for non-default instances.
- Verified end-to-end against a real Hermes v0.18.0 install: two independent
  `aphrodite setup` installs running concurrently on distinct port pairs with
  zero conflicts, plugin registration confirmed via `hermes plugins list`.

### Chore

- Synced `package.json` and `README.md` version references that had drifted
  behind the `crates/aphrodite` / `crates/aphrodite-hermes` Cargo.toml version.

## v0.7.0 - Atomization + Live Containers (2026-06-17)

### Plugin Atomization - 29 Nested Modules

Three monolithic files split into deeply-nested single-responsibility modules:

| Package    | Modules                                                                                                                                                | Max lines |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | --------- |
| `_core/`   | config, store, template, struct, state, **init**                                                                                                       | 244       |
| `_hooks/`  | catalog, classify, diff, files, git, live, prefetch, rebuild, reclassify, search, session, session_helpers, stats, terminal, test, transform, **init** | 245       |
| `_marker/` | classify, compress, marker, parse, preview, **init**                                                                                                   | 246       |

Each file exports exactly one function. No file exceeds 250 lines. Originals
preserved as `.py.bak`.

### Live Containers - Streaming Terminal Output

`aphrodite_poll_container(hash)` - LLM never blocks on terminal output:

- Process runs in background thread, output streams to container
- Marker returned instantly - `<<<LIVE:hash|terminal|streaming>>>`
- Poll anytime for partial output + status (running/done/error)
- Content accumulates as process runs

### CCR_UNRESOLVED Fix - Dual-Store Guarantee

Every proxy compress/fetch now mirrors to inline zlib store:

- `_resolve_one`: proxy fetch → `_inline_store_put`
- `_transform_terminal_hook`: proxy compress → `_inline_store_put`
- `_transform_tool_result`: proxy compress → `_inline_store_put`
- Content always in both proxy SQLite AND inline store

### Persistent Markers - Session Resume

`_recent_markers` persists across restarts:

- `atexit` saves last 100 markers to `~/.hermes/aphrodite/recent-markers.json`
- `on_start()` restores on session begin
- TOC populated from previous session immediately

### Prefetch + ETA Schedule

`aphrodite_prefetch(paths)` - background file read + compress:

- Threads read files, classify, compress via proxy
- Markers returned instantly - agent continues
- `aphrodite_prefetch_status()` - live ETA schedule per file
- Status: LOADING → READY (with elapsed time) → ERROR

### TOC - Table of Contents with Retrieve? Recommendations

`aphrodite_catalog(mode='toc')` - compact decision table:

- Shows every CCR entry with hash, type, size, preview
- Retrieve? column: NO for clean outputs, YES for content worth retrieving
- Agent checks TOC before any retrieval - eliminates blind retrieval reflex

### Classifier Expansion

From 10 types → 28 types:

- New: write_file, log, browser_snapshot, web_search, image_generate, todo,
  memory, cronjob, session_search
- New language support: code_ts (TypeScript), code_sh (Shell)
- All 28 types have TOML templates per model family

### Classifier Poll - Zero-Token Clean Outputs

`_classifier_says_skip()` suppresses CCR for inert content:

- 0E/0W builds → preview inline, no marker
- exit=0 terminals → skip CCR
- 0-match searches → skip CCR
- TOML toggle: `[compression].classifier_poll = true`

### Model-Aware Templates

Three template families per model:

- `compact` (Claude): `[type:key=val]` metadata only
- `code_first` (DeepSeek): code signatures before metadata
- `balance` (GPT): metadata + first signature
- TOML: `[previews].model_family = "code_first"`

### Code Structure Maps

Code previews show navigable structure:

- Rust: fn signatures, struct counts, impl counts
- Python: def signatures, class counts
- Go: func signatures, type counts
- JS/TS: function signatures, class counts
- Shell: function detection

### TOML-Driven Configuration

All features configurable in `aphrodite.toml`:

- `[compression]` - 14 knobs (thresholds, engine, classifier poll, code
  multiplier)
- `[previews]` - 4 knobs (model_family, code_structure_map, preview_max_chars)
- `[prompts]` - 3 knobs (retrieve_guidance, ccr_marker_hint,
  catalog_intent_hints)
- `[templates.preview.{family}]` - 18 per-type format strings × 3 families
- `[templates.marker]` - CCR block format + hint string
- `[templates.prompts]` - 5 prompt templates
- `[templates.reverse]` - 25-type key map

### Retrieval Bait Removal

All explicit `(use aphrodite_retrieve)` instructions removed:

- Terminal/build CCR markers: clean pointers, no bait
- Catalog entries: no per-marker retrieve commands
- Session injection: "retrieve if preview doesn't tell you enough"
- Context engine: "use if needed" instead of "retrieve with:"
- Proxy guidance: "retrieve only if preview hints at useful content"

### Agent Compatibility Documentation

22 platforms researched and documented:

- 9 direct integration (Hermes, Aider, OpenHands, Codex, Cline, Continue, Cody,
  PostHog, Qodo)
- 3 MCP-native (Cline, Cloudflare, Vercel)
- 4 future SDK targets (Vercel AI SDK, Cloudflare Agents SDK, MCP Protocol,
  OpenAI Agents SDK)

### Context Engine Default-On

`[compression].context_engine = true` - no `APHRODITE_CONTEXT_ENGINE=1` needed.
Engine registers automatically at plugin load.

### Post-Rebuild Proxy Auto-Restart

`aphrodite_rebuild()` now: kill proxies → copy binary → restart both → query
version. One call replaces the binary without manual intervention.

### CI - Multi-Platform Builds

- 4 targets: Linux x86_64, macOS arm64, macOS x86_64, Windows x86_64
- Binary naming: full Rust triple (e.g., `aphrodite-aarch64-apple-darwin`)
- Shared cache between Check and Build workflows
- Nightly toolchain everywhere
- Tag trigger: `Aphrodite/v*` - single run per release

### Release Automation

- `--minor` flag for feature bumps
- All 4 version locations auto-bumped: Cargo.toml, \_core/config.py,
  pyproject.toml, **init**.py
- `scripts/release-notes.sh` - shell-safe template generator
- Tag format: `Aphrodite/v*`

### Plugin Lifecycle

- `on_start()` auto-launches both proxies on session begin
- Binary auto-downloaded from GitHub releases if missing
- Plugin symlinks to repo for instant code updates
- `env_passthrough` configured for API key forwarding

### Tools: 14 (was 10)

| Tool                        | Description                    |
| --------------------------- | ------------------------------ |
| `aphrodite_retrieve`        | Resolve CCR markers            |
| `aphrodite_compress`        | Compress content via proxy     |
| `aphrodite_stats`           | Proxy health, engine status    |
| `aphrodite_rebuild`         | Rebuild, kill proxies, restart |
| `aphrodite_files`           | Tracked file references        |
| `aphrodite_diff`            | Turn history                   |
| `aphrodite_search`          | Trigram-indexed CCR search     |
| `aphrodite_test`            | Smoke test suite               |
| `aphrodite_catalog`         | Full catalog + TOC mode        |
| `aphrodite_reclassify`      | Retroactive metadata           |
| `aphrodite_prefetch`        | Background file read           |
| `aphrodite_prefetch_status` | Live ETA schedule              |
| `aphrodite_poll_container`  | Streaming terminal output      |
| `aphrodite_benchmark`       | Performance benchmark          |
