# Desktop build and reload

How a source change in the checkout reaches the running Hermes desktop app, and
how to verify it did. The app is Electron; the agent backend is Python in the
same checkout.

## Where the running app lives

A packaged build runs from `apps/desktop/release/<platform>-<arch>/<Product>.app`
(`Hermes.app`), not from `/Applications`. The process line names it:

```sh
ps -Ao pid,command | grep '<Product>.app/Contents/MacOS'
```

Inside the bundle:

| Path                                         | Holds                                                               |
| -------------------------------------------- | ------------------------------------------------------------------- |
| `Contents/Resources/app.asar`                | main-process bundle, package.json, assets (a few MB)                |
| `Contents/Resources/app.asar.unpacked/dist/` | the renderer AND the electron main/preload bundles (hundreds of MB) |

The electron-builder config sets `asar.unpack: ['**/*.node', '**/prebuilds/**',
'dist/**']`, so `dist` is never inside the archive - it is a real directory on
disk. That is the seam a renderer change uses.

## Reload a renderer change without repackaging

```sh
# 1. Build the renderer + electron bundles from the checkout
pnpm --filter hermes run build

# 2. Prove the new code is in the build (pick a string unique to the change)
grep -rl '<new string>' apps/desktop/dist/assets | head
test -f apps/desktop/dist/hermes-build.json # build stamp: commit + output hash

# 3. Replace the unpacked renderer in place (the app may keep running)
rsync -a --delete apps/desktop/dist/ \
	"apps/desktop/release/<platform>-<arch>/<Product>.app/Contents/Resources/app.asar.unpacked/dist/"

# 4. Restart the app; it loads the new files from disk
```

The swap is safe while the app runs: the files are read at startup, and the
next launch sees the new tree. Verify the swap with the same `grep` against the
unpacked `dist/assets`, not only against the source build.

## Full packaging, and when not to use it

`pnpm --filter hermes run dist` is `build` + `builder` (electron-builder). It is
the path for a shippable app/DMG, not for loading a change:

- `dist` builds the DMG too, and the DMG step needs `HERMES_PYTHON` pointing at
  the prepared build interpreter; without it the run stops at `prepare-dmgbuild`
  with "Set HERMES_PYTHON to the prepared build interpreter".
- `pnpm --filter hermes run builder -- --dir` skips the DMG and needs no Python,
  but on a large checkout or an external volume electron-builder can spend many
  minutes CPU-bound before it writes anything into the bundle. Check progress by
  CPU time (`ps -p <pid> -o time`) and by whether `Contents/Resources` is being
  written - not by wall-clock alone.
- A running app's bundle is not a good repack target. If the full repack is
  genuinely needed, do it with the app quit; the unpacked-dist swap above is the
  restart-friendly alternative for renderer/main-bundle changes.

## Backend changes

The kanban dashboard and other plugin APIs are Python modules in the checkout
(`plugins/<name>/dashboard/plugin_api.py`). The gateway loads them at startup;
a restart of the app (or of the gateway serving `hermes webapp`) picks them up -
no renderer rebuild needed. A dashboard API loaded from a standalone module path
has no package context: a sibling helper must be loaded by path (importlib
`spec_from_file_location`), not with a relative import.

## Verify after restart

- The app process is the new bundle: `ps -Ao command | grep <Product>.app`.
- The renderer carries the change: `grep` the new string in the unpacked
  `dist/assets`.
- The backend answers: hit the plugin route through the gateway (a 200 with the
  new field), or run the module's own probe against a real store.
- The build stamp names the commit you think it does (`dist/hermes-build.json`);
  a stamp from an older commit means the build step did not rerun.
