# Renaming submodule paths fleet-wide

Answers: how to move N pinned submodules to new paths (PascalCase to upstream
spelling, a reorganisation, a new root) without breaking the index, the gitdirs,
or every path dependency that names them.

## Four things move together

A submodule is four linked records. Renaming only the directory leaves the tree
in a state where `git submodule status` and `git status` both fail:

| Record          | Location                      | Symptom when stale                                                |
| --------------- | ----------------------------- | ----------------------------------------------------------------- |
| index gitlink   | `.git/index`, mode `160000`   | `fatal: no submodule mapping found in .gitmodules for path <old>` |
| working tree    | `<path>/`                     | empty directory, or files at the old name                         |
| gitdir          | `.git/modules/<path>/`        | `fatal: not a git repository`                                     |
| `core.worktree` | inside that gitdir's `config` | `git -C <path> ...` cannot chdir to the old path                  |

Move all four, then `git submodule sync` **and** `git submodule init`.

## Procedure

1. **Inventory before mutating.** Three sets must agree: index gitlinks
   (`git ls-files -s | awk '$1==160000'`), `.gitmodules` `path` values, and
   on-disk directories. A mismatch here is the reason the first `git submodule`
   command fails, and it must be repaired, not worked around.
2. **Derive the target from the URL**, not from the old name:
   `https://github.com/<owner>/<repo>.git` -> `Module/<owner>/<repo>`, keeping
   the URL's own spelling (some orgs are `RustCrypto`, `KillTheMule`, `GREsau`;
   GitHub paths are case-insensitive but the canonical spelling is in the URL).
   Build the whole mapping and print it before touching anything.
3. **Resolve collisions explicitly.** Two entries can point at one upstream repo
   (a monorepo pinned twice, two versions of one crate). Disambiguate the leaf
   with the thing that distinguishes the pin - the crate name or the version -
   and say so; never let the second rename silently overwrite the first.
4. **Move the gitlink by index surgery, not `git mv`.** `git mv` needs the
   working tree to exist, and an uninitialised submodule has none:

    ```sh
    sha=$(git ls-files -s "$old" | awk '$1==160000{print $2}')
    git rm --cached -q "$old"
    git update-index --add --cacheinfo "160000,$sha,$new"
    ```

5. **Move the directory, the gitdir, and rewrite the pointer.**
   `mv <old> <new>`, `mv .git/modules/<old> .git/modules/<new>`, then rewrite
   `<new>/.git` to `gitdir: <relpath from <new> to the gitdir>` and set
   `git config --file <gitdir>/config core.worktree <abs path>`.
6. **Rewrite `.gitmodules` whole**, with `[submodule "<new>"]`, `path = <new>`,
   and the URL unchanged, then:

    ```sh
    git submodule sync --recursive # updates config for EXISTING entries
    git submodule init             # CREATES the config entries
    ```

    `sync` alone leaves every entry `-` in `git submodule status`, because it
    edits `submodule.<name>.url` only where the section already exists.

7. **Repoint every reference.** Path dependencies (`Cargo.toml`), the spike and
   gallery manifests, the fleet driver script, `.prettierignore` (it often lists
   every submodule path), and prose in the docs. Grep for the old owner prefix
   after the per-entry replacements: `Module/ZedIndustries/` still appears bare
   in files that name a directory rather than a leaf.

    Include the files that enumerate modules as data - a selection/roster set
    (`Module/Selection/<Group>.txt`), a module manifest, a CI matrix. They are
    not source and no compiler reads them, so a stale entry survives every gate
    and only shows up when the driver that consumes it selects nothing:

    ```sh
    # every roster entry must still be a real submodule path
    git config -f .gitmodules --get-regexp '\.path$' | awk '{print $2}' | sort > /tmp/real
    cat Module/Selection/*.txt | sort -u | comm -23 - /tmp/real # must print nothing
    ```

    A roster line that survives only because the map already spelled it the new
    way (an entry renamed before the mapping was built) is the usual single
    straggler - fix it by hand and re-run the check.

## Case-insensitive filesystems silently no-op a case-only rename

On APFS and on default macOS volumes,
`os.rename("Module/Dtolnay", "Module/dtolnay")` and `mv` both succeed while the
directory keeps its old spelling, and `os.path.isdir(new)` returns **True**
because the filesystem resolves it. Every existence check lies.

- Rename through a temp name: `src -> src__tmp -> dst`.
- Detect the real spelling from the parent's `os.listdir` (or `ls | grep -x`),
  never from `isdir`/`test -d`.
- After a fleet rename, `ls Module` and `ls .git/modules/Module` and compare the
  actual names; a leftover PascalCase owner dir is the tell that a move did not
  happen.

## Nested submodules carry their own pointer

A submodule can contain submodules of its own. Their `.git` files hold a path
through the old parent
(`gitdir: ../../../../../.git/modules/Module/Old/Parent/ modules/x/y`), so a
parent rename breaks them even though the gitdir moved with the parent. Fix
every `.git` FILE under the fleet whose content names an old path: substitute
the mapping, confirm the resolved target exists, rewrite, and set that gitdir's
`core.worktree`. `git status` failing with `not a git repository: <path>` inside
a submodule is this symptom.

## Verify

```sh
git submodule status                       # rc 0, one line per entry, no fatal
git status --short                         # rc 0; ' m' lines are content, not path errors
git -C --short HEAD < new-path > rev-parse # the pointer resolves
cargo metadata --no-deps                   # path dependencies still resolve
```

Then grep the whole tree for every old path prefix and expect zero hits. Count
entries, not lines: `git submodule status | wc -l` must equal the roster size,
and a `.strip()` on captured output eats the leading status space of the first
line (a clean submodule prints ` <sha> <path>`), so parse the status character
from the raw output or from `--porcelain`.

## Pitfalls

- **A stale roster file fails silently, and it fails as "nothing to do".** A
  group list that still holds old paths makes the driver select zero modules and
  exit 0, which reads like success. Validate roster entries against
  `.gitmodules` (see step 7) as part of the rename, not when someone next runs
  `Init`.
- **Do not "repair" a half-renamed `.gitmodules` by editing it again.** When the
  name is new but the gitlink is old, every submodule command dies with
  `no submodule mapping`; the repair is moving the gitlink to the new path.
- **Never assume the fleet was consistently named before you arrived.** One
  entry already converted and 60 not is the normal state of an interrupted
  attempt. Inventory first, and treat "the tool says there is no mapping" as a
  fact about the index, not a reason to hand-edit config.
- **`git submodule sync` is not `init`.** Sync updates entries that exist; init
  creates them. A rename needs both, in that order.
- **Do not re-clone to rename.** Moving `.git/modules/<old>` preserves every
  local object and the checkout; a deinit-and-reinit downloads the whole fleet
  again (which for an editor or GPU monorepo is many gigabytes).
