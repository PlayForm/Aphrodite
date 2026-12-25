**[Compare Aphrodite/v1.8.2...Aphrodite/v1.8.3](https://github.com/PlayForm/Aphrodite/compare/Aphrodite/v1.8.2...Aphrodite/v1.8.3)**

## Aphrodite v1.8.3 💋 Plugin v2.3.5

### Summary

`1.8.3` adds one opt-in directive knob and refreshes the dependency pins. The
active-directive block used to be re-rendered on every `pre_llm_call`: a session
with `focus` / `foresight` / `lazy` active paid for the full directive bodies on
every turn, not only the opening one. `[directives] inject_once = true` turns
that block into a conversation-start orientation - it renders on
`turn_counter == 0` and is suppressed on later turns - while the default
(`false`) keeps the existing repeat-every-turn behaviour, so `swap` still takes
effect on the very next turn.

### Changes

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
  published, so `Publish-Headroom-Core` skips).
- **CI action pins**: `softprops/action-gh-release` v3.0.4 -> v3.1.0,
  `EmbarkStudios/cargo-deny-action` v2.1.3 -> v2.1.5, `dtolnay/rust-toolchain`
  commit pin refreshed, dev `prettier` `3.10.1 -> 3.10.3`.
- **Version track**: `crates/aphrodite` + `crates/aphrodite-hermes` + the
  `aphrodite-hermes` dependency pin + `package.json` -> `1.8.3`; README release
  badge -> v1.8.3. `plugin.yaml` `2.3.4 -> 2.3.5` with its `install_message`
  header and the plugin README badge. `SECURITY.md` and `Maintain/SECURITY.md`
  name the `1.8.3` / `2.3.5` pairing.

### What this release does not include

No compression, classifier, preview, store or proxy behaviour changes beyond the
opt-in `inject_once` gate. The `1.8.2` bounded-lock contract, the `1.8.1` marker
arithmetic and the `1.8.0` retention caps are carried over untouched; the
headroom fork does not move at all this cycle.

### Infrastructure

- crates.io availability before tagging: `aphrodite` `max_version` 1.8.2,
  `aphrodite-hermes` `max_version` 1.8.2 -> `1.8.3` / `1.8.3` free;
  `aphrodite-headroom-core` 0.2.1 already published, so its job short-circuits.
- Toolchain: nightly `1.103.0-nightly (bd0fb336e 2026-12-21)`; `rustfmt --check`
  clean on every touched file, so the bump introduces no formatting drift.
- Gates on the final release tree: `cargo clippy -p aphrodite -p aphrodite-hermes
  -- -D warnings` ✅ (the CI invocation) · `cargo fmt --all -- --check` ✅ ·
  `cargo build --release -p aphrodite -p aphrodite-hermes` ✅ · `cargo test -p
  aphrodite -p aphrodite-hermes --release` 580 passed, 1 ignored, 2 pre-existing
  Windows-only path failures (`test_prefetch_refuses_hermes_home` -
  `~/.hermes` is a symlink here, so `canonicalize` returns a verbatim path that
  the prefix check misses; `test_retrieve_path_outside_workspace_is_denied` -
  hardcoded `/etc/hosts`) · `cargo package -p aphrodite --list` includes all
  `src/builtin_directives/*.md` ✅ · `cargo publish --dry-run -p aphrodite` ✅
  (package builds; `aphrodite-hermes` dry-run cannot resolve `aphrodite 1.8.3`
  until the first crate is published - CI publishes in dependency order with
  `--no-verify`).
- Release chain: `Aphrodite/v1.8.3` drives `Build.yml` (Release -> 4-target
  matrix -> `Finalize`, which regenerates the child's in-tree `SHA256SUMS.txt`,
  pushes it to `plugins/aphrodite`, and tags the child `v2.3.5`); `Publish.yml`
  then chains on that run to publish `aphrodite` and `aphrodite-hermes` `1.8.3`
  and bump the parent gitlink.
- `BINARY_VERSION` moves to `1.8.3` after the release assets exist - it names a
  release, so it is set last.

### What Ships

`Build.yml`'s 4-target matrix (`aarch64-apple-darwin`, `x86_64-apple-darwin`,
`x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`) stages, per target, the
`aphrodite` binary + `libaphrodite_hermes` dylib + a `SHA256SUMS-<target>.txt`
(4 targets × 3 files = 12 artifacts; `Finalize` enforces all 12).

| Artifact                                                             | Platform                                 |
| -------------------------------------------------------------------- | ---------------------------------------- |
| `aphrodite-<target>` / `libaphrodite_hermes-<target>.{so,dylib,dll}` | per matrix target                        |
| `SHA256SUMS-<target>.txt`                                            | checksums for that target's two binaries |
| Plugin v2.3.5                                                        | Hermes (standalone repo, `v2.3.5` tag)   |
| `aphrodite` / `aphrodite-hermes` 1.8.3                               | crates.io, by `Publish-Aphrodite`        |

### Links

- **Full Changelog**: https://github.com/PlayForm/Aphrodite/compare/Aphrodite/v1.8.2...Aphrodite/v1.8.3
- **CHANGELOG.md**: [CHANGELOG.md](CHANGELOG.md)
- **Plugin**: https://github.com/PlayForm/Aphrodite-Hermes
- **Headroom Fork**: https://github.com/PlayForm/Headroom
- **crates.io**: https://crates.io/crates/aphrodite
