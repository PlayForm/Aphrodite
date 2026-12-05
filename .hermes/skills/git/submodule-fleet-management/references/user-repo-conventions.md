# User repo conventions (interpreting remote/branch state)

- **`Source`** is the user's canonical remote (e.g.
  `ssh://git@github.com/<User>/<Repo>.git`) — fetch/push target. A repo with
  only `Source` and no `origin` is normal.
- **`Parent`** exists ONLY for actual forks (points at the upstream fork-source,
  e.g. `ohmyzsh/ohmyzsh` for the ZSH repo). A host-only `Parent`
  (`ssh://git@github.com/.git`) is the empty-Parent bug — strip it.
- Working branch is **`Current`**; **`Integration`** is a second branch that
  exists ONLY on module repos - a repo carrying a `Parent` remote, i.e. a
  vendored upstream we actually modified. A Source-only repo is a container
  (submodule pointers + format commits) and lives on `Current` alone. Retiring
  a stray `Integration` from a container: `git merge --ff-only
  Source/Integration` into `Current`, push, then delete the local branch and
  `git push Source --delete Integration` - never delete before the
  fast-forward, or its commits are orphaned.
- **Both `Current` and `Integration` track `Source/<same name>`.** An
  upstream-less branch is a bug, not the default. Write
  `branch.<name>.remote`/`branch.<name>.merge` (or `--set-upstream-to`) only
  after `git ls-remote --heads Source` confirms the remote branch exists -
  writing an upstream for a nonexistent ref turns a silent no-op into a hard
  `pull` failure. An upstream-less branch inside a SUBMODULE also blocks the
  parent: `git push --recurse-submodules=on-demand` aborts (`changes that can
  not be found on any remote`) while a recorded gitlink points at a commit that
  is on no remote - publish the submodule branch first.
- **Remote order is `Source`, then `Parent`, in `.git/config`.** `git remote`
  and `git remote -v` sort ALPHABETICALLY and will still print `Parent` first;
  the order that matters is config order (`git config --list`), which is what
  `git fetch --all` and the fleet scripts read. Reorder by swapping the two
  `[remote "..."]` blocks in place, never by re-serialising the file.
- **The `git sync` alias is deliberately failure-tolerant** (`git pull ... ||
  true ; git push ... || true`): it always exits 0, so its status proves
  nothing. A fleet run must invoke pull and push as separate steps and record
  each exit code, or a rejected push looks identical to a clean sync.
- A `Parent` remote with a broken URL (e.g. `ssh://git@github.com/.git`) is a
  copy-paste artifact, not a config the user relies on — removing it is safe.
- Dotfiles are symlinks into a dotfiles git repo — edits to `~/.zshrc`,
  `~/.bashrc` show up as repo modifications; the user commits them.
