# DOCS-UPDATE - .hermes architecture docs refreshed to match Development (v1.4.6 / 2.1.4)

Date: 2026-09-17 · Branch: Development · Binary 1.4.6 · Plugin 2.1.4 · macOS.
Every claim below was verified against the live source before writing (line
numbers are current, confirmed by grep - not carried over from the old docs).

## Files updated

### .hermes/uml/ (12 files + README)

| File                    | What changed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| README.md               | Title v1.3.4 → v1.4.6; table rows 01/04/08/09/10/11 rewritten (plugin startup, generated `_bindings.py` FFI, hotreload home, tag-push publish, runtime home, SplitEvent);<br>cross-cutting findings: added "Removed in the 1.4.6 cycle" bullet (skills dev-side, `list_skills` FFI, S2 navigation, installers, `profiles/`, `.githooks/`);<br>dead-path line refs updated (resolve.rs:68, retrieve.rs:122).                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| 01-startup.md           | All line refs refreshed (main.rs:31/98/229/251/371/768, config.rs:301/410, proxy.rs:656/130, sqlite.rs:113/in_memory.rs:100);<br>NEW "Plugin startup (register())" section + sequence diagram: `_load_dylib` with `_ensure_binaries` auto-fetch → `_probe_dylib` subprocess sentinel → `_configure_ffi` (bind_to/fallback/`_REQUIRED_VOID_P`) → layout self-heal `check_and_heal()` → `aphrodite_hermes_materialize_directives` → per-hook/per-tool registration → `_start_proxy` (pre-launch health probe, ≤5s poll).                                                                                                                                                                                                                                                                                                                                                                  |
| 02-chat-compression.md  | Line refs refreshed (proxy.rs:926/2103/1336/483/516/533/1946/1926/2088/2096, ccr/mod.rs:100, tool_calls test :3440).<br>No structural change - proxy path still never calls transforms/stage2/struct_extract.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| 03-retrieve.md          | Line refs refreshed (retrieve.rs:47/164/200, resolve.rs:185/115/60, marker.rs:14/167/162).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| 04-hook-ffi.md          | Rewritten FFI path: declarations now come from the generated `_bindings.py` (cbindgen → ctypesgen, `build.rs`) replayed via `bind_to(dylib)`, manual `_manual_ffi_setup` fallback, `_ensure_ffi_argtypes`, `_REQUIRED_VOID_P` assertion (7 exports), `_probe_dylib` subprocess sentinel, `_read_str` NULL guard, `_call_json` forced `c_void_p` restype + free through the SAME dylib handle;<br>`list_skills` REMOVED (bridge exports: dispatch_tool/call_hook/get_schemas/get_hooks/version/proxy_health/materialize_directives/free_string/list_tools/get_schema);<br>hook list = 6 (`on_session_start`, `pre_tool_call`, `transform_tool_result`, `transform_terminal_output`, `pre_llm_call`, `post_llm_call`);<br>all line refs refreshed (hermes lib.rs:235/297/108/489/498, hooks.rs:121/437/462, flow.rs:64, tools.rs:19/68/516, core lib.rs:141/536, shim:492/636/1167/1106). |
| 05-ccr-lifecycle.md     | Line refs refreshed (state.rs:289/307/332/343/417, session.rs:38, proxy.rs:516/533/734);<br>"catalog_summary lists recent 5" → delta-only emission (`last_emitted_marker_count/file_count`, +N new compressions this turn).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| 06-sse-streaming.md     | Line refs refreshed (proxy.rs:781/668/1032/918/1124/926).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| 07-config-resolution.md | Line refs refreshed (config.rs:301/410, config_loader.rs:23/75/89/109/133, proxy.rs:130);<br>`api_url` default now EMPTY (provider-specific defaults dropped, `model` = "gpt-4o");<br>inert list extended: `PreviewsConfig` dead keys `model_family`/`code_structure_map`/`preview_max_chars`/`rust_preview_lines` (declared, zero read sites).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| 08-dylib-hotreload.md   | Hot-reload mechanics rewritten: copies now land in `~/.hermes/aphrodite/hotreload/<name>.<pid>.<gen>` (NOT the old in-tree `.hotreload/`);<br>`_reap_stale_hotreloads` + `_pid_alive` sweep (dead PIDs removed, newest gen kept per live PID) + atexit cleanup;<br>`_probe_dylib` once-per-path subprocess smoke test before in-process load; process-global `_process_state` holder for multi-home re-exec;<br>auto-fetch via `download.sh` → `~/.hermes/aphrodite/binaries/` with `_check_version_published` guard; FFI configured on every load (bind_to/fallback/assertion).                                                                                                                                                                                                                                                                                                        |
| 09-release-ci.md        | Publish.yml corrected: on a plain `Aphrodite/v*` tag push the `aphrodite` (:197) and `aphrodite-hermes` (:235) publish steps DO fire;<br>only `aphrodite-headroom-core`'s publish step is dispatch-only (:157, its version-check :143 runs on tag too);<br>added Test job packaging guard (builtin_directives/*.md in `cargo package --list`); Build.yml refs refreshed (:53/73/154/165/205, 12 assets);<br>note that `.githooks`, installers, `profiles/` no longer exist.                                                                                                                                                                                                                                                                                                                                                                                                             |
| 10-component.md         | Plugin is now a pure loader: `_probe_dylib`/layout_check/download.sh;<br>new `~/.hermes/aphrodite` runtime-home subgraph (binaries/, directives/, hotreload/, config/db/log);<br>bridge box no longer claims skills (exports = dispatch/hooks/schemas/version/health/materialize, no skill export);<br>directives embedded in the core crate (`builtin_directives/*.md`); legacy plugin-dir `binaries/` copies are warning-flagged fallbacks;<br>boundary notes updated.                                                                                                                                                                                                                                                                                                                                                                                                                |
| 11-data-model.md        | `AphroditeState` class updated: `inline_store` is now `HashMap` + `inline_order: VecDeque` (was VecDeque-of-tuples, bug 18-P14);<br>added `SplitEvent` class + chain-split fields (`chain_split_enabled`/`min_segments`/`floor`/`max_segments`/`split_events`/`split_segment_map`), `session_inject`, `bg_tasks`, `poll_worker_enabled`, `last_emitted_marker_count/file_count`, `engine_threshold_pct`, `catalog_mode`;<br>line refs refreshed (state.rs:27/193/160/183/210, directives.rs:56/157, flow.rs:240/199/251, proxy.rs:189/113, ccr/mod.rs:40, session.rs:38/66);<br>catalog_summary delta-only note.                                                                                                                                                                                                                                                                        |

### Other files

| File                                 | What changed                                                                                                                                                                                                                                                                                                          |
| ------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| .hermes/notes/RELEASE-METHODOLOGY.md | Two example plugin tags `v2.1.3` → `v2.1.4` (PART 3 + A1 Action 6).<br>No other stale claims found - githooks/installers/profiles references were already gone;<br>the PART 4 Publish.yml row already documents tag-push publishing for aphrodite/aphrodite-hermes (matches current `.github/workflows/Publish.yml`). |
| README.md                            | Plugin badge `v2.1.3` → `v2.1.4` (explicit version-bump spot; binary badge v1.4.6 was already correct).                                                                                                                                                                                                               |

## Not updated (deliberately)

- **.hermes/AGENTS.md - BLOCKED**: the write was rejected by the host's
  protected-agent-instruction-file guard (approval prompt timed out). It still
  contains the stale `v2.0.6` plugin version line; needs a follow-up edit
  (v2.1.4, runtime-home paths, layout self-heal, directives-via-binary, drop the
  dead `Maintain/CHANGELOG.md` key-path row).
- **.hermes/CLAUDE.md - removed**: commit `24c8258` ("chore: remove CLAUDE.md
  project rules document") deleted it this session; not recreated. AGENTS.md is
  the canonical dev-context doc.
- `.hermes/classification/**`, `.hermes/skills/**`, `.hermes/release/**`,
  `.hermes/release-notes/**`,
  `.hermes/notes/{ISSUE-11-*,HERMES-UPDATE-ERROR-*,DOCKET-*}`, `docs/**`,
  `plugins/**`, `crates/**`, `tests/**` - out of scope (snapshots/investigation
  records/public docs).

## Stale-term grep (files updated above)

`v2.0.6`, `9 skills`, `ships skills`, `v2.1.3`, `v1.3.4`, `s2-probe`,
`s2-navigate`, `aphrodite_navigate`, `list_skills`, `install.sh`, `profiles/`,
`.githooks` →

**Zero remaining stale claims.** Every hit is an intentional historical mention
("removed in the 1.4.6 cycle" statements in `.hermes/uml/README.md`,
`.hermes/uml/04-hook-ffi.md`, `.hermes/uml/09-release-ci.md`).

## Prettier verification

`node node_modules/prettier/bin/prettier.cjs --write` then `--check` on all 14
touched files (repo `.prettierrc`: tabs, width 100, proseWrap preserve):

```
All matched files use Prettier code style!   (exit 0)
```

## Source-verified facts driving the rewrite (spot list)

- Versions: `crates/aphrodite/Cargo.toml` + `crates/aphrodite-hermes/Cargo.toml`
  = 1.4.6, dep pin 1.4.6, `package.json` 1.4.6, `plugins/aphrodite/plugin.yaml`
  2.1.4, `plugins/aphrodite/BINARY_VERSION` 1.4.6.
- Directives: `crates/aphrodite/src/builtin_directives/*.md` (7 files, embedded
  via include_str!), FFI export `aphrodite_hermes_materialize_directives`
  (`crates/aphrodite-hermes/src/lib.rs:541`, impl `src/directives.rs:153`),
  called from `register()` with `home_dir=b""` →
  `~/.hermes/aphrodite/directives`.
- Layout self-heal: `plugins/aphrodite/layout_check.py` (`check_and_heal`) +
  `layout_schema.json`, invoked at `register()` (best-effort, never raises).
- FFI: `plugins/aphrodite/_bindings.py` (generated by
  `crates/aphrodite-hermes/build.rs`), `bind_to(dylib)` + `_manual_ffi_setup`
  fallback + `_REQUIRED_VOID_P` (7 symbols), `_probe_dylib` subprocess sentinel
  (once per path), `_read_str` NULL guard, `_call_json` forced `c_void_p` +
  same-handle free, per-hook/per-tool try/except.
- Removed, verified absent: S2 (`s2-probe`/`s2-navigate`/`navigate.rs`/
  `aphrodite_navigate`/`navigation` feature), `aphrodite_hermes_list_skills`,
  `Maintain/install.sh/.ps1/.bat` (commit 846c490), `profiles/` (6390270),
  `.githooks/` (b16a5ec).
- Publish: tag push publishes `aphrodite` (:197) + `aphrodite-hermes` (:235);
  headroom-core publish dispatch-only (:157).
- Config: `api_url` default `""`, dead `PreviewsConfig` keys (config.rs:255-260,
  zero read sites).
