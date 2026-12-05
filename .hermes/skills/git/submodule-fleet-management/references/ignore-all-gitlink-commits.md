# Keeping `ignore = all` while committing gitlink moves

Use when `.gitmodules` marks submodules `ignore = all` on purpose (the marker
keeps submodules out of `git status`/`git add` so pointers move by hand) and the
parent commit must still record a pointer move.

## What the marker actually does

- `git add <path>` prints `hint: Skipping submodule due to ignore=all` and stages
  nothing.
- `git status` shows nothing; `git show --stat` and `git diff` HIDE gitlink
  changes even after they are committed - review with `--ignore-submodules=none`
  or read the tree (`git ls-tree HEAD <sub>`).
- `git submodule status` ignores the setting, so `+` still reports the drift.
- It hides the marker from nobody: `git config -f .gitmodules --list` and a plain
  `grep -c '^ignore = all' .gitmodules` are the only honest census. A convention
  documented only in hook headers will not show up in a code search that is
  scoped to docs.

## Pin resolution: which commit may be recorded

A gitlink may only name a commit that a remote can serve. Resolve the pin in
this order - the first rule that applies wins:

| # | Condition | Pin |
|---|---|---|
| 1 | HEAD equals the remote tip of the submodule's CURRENT branch | HEAD |
| 2 | the current branch exists on the remote at a different sha | the remote tip of that branch, and warn: local commits are unpublished |
| 3 | the current branch does not exist on the remote | the remote tip of the default branch |

Pinning the **default** branch unconditionally is wrong in a fleet whose
submodules sit on `Integration`: it silently points the parent at unmodified
upstream code. Pinning the **working-tree HEAD** unconditionally is worse: it
records a commit that exists only locally, and the parent's next
`git push --recurse-submodules=on-demand` aborts with
`The following submodule paths contain changes that can not be found on any remote`.

## Pre-commit hook (shape verified end to end)

```sh
#!/usr/bin/env bash
set -u
cd "$(git rev-parse --show-toplevel)" || exit 0
[ -f .gitmodules ] || exit 0
[ "${SKIP_SUBMODULE_SYNC:-0}" = "1" ] && exit 0
git symbolic-ref -q HEAD >/dev/null 2>&1 || { echo "pre-commit: detached HEAD" >&2; exit 1; }

sub() { env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C "$1" "${@:2}"; }

pin() {
	p="$1"; u="$2"
	[ -e "$p/.git" ] || { echo "pre-commit: $p: not initialised" >&2; return 0; }
	head=$(sub "$p" rev-parse --verify -q HEAD 2>/dev/null) || return 0
	cur=$(sub "$p" rev-parse --abbrev-ref HEAD 2>/dev/null) || cur=""
	rurl=$(sub "$p" remote get-url Source 2>/dev/null) || rurl="$u"
	lsr=$(sub "$p" ls-remote --symref --heads "$rurl" 2>/dev/null) || {
		echo "pre-commit: $p: ls-remote failed, gitlink unchanged" >&2; return 0; }
	def=$(printf '%s\n' "$lsr" | awk '/^ref: /{sub("refs/heads/", "", $2); print $2; exit}')
	remote_cur=$(printf '%s\n' "$lsr" | awk -v b="refs/heads/$cur" '$2 == b {print $1; exit}')

	tip=""
	if [ -n "$remote_cur" ] && [ "$remote_cur" = "$head" ]; then
		tip="$head"
	elif [ -n "$remote_cur" ]; then
		tip="$remote_cur"
		echo "pre-commit: $p: $cur has local commits not on the remote - pinning the remote tip" >&2
	elif [ -n "$def" ]; then
		tip=$(printf '%s\n' "$lsr" | awk -v b="refs/heads/$def" '$2 == b {print $1; exit}')
	fi
	[ -n "$tip" ] || { echo "pre-commit: $p: no remote tip, gitlink unchanged" >&2; return 0; }

	old=$(git ls-files -s -- "$p" 2>/dev/null | awk '{print $2}')
	[ "$old" = "$tip" ] && return 0
	if git update-index --cacheinfo "160000,$tip,$p" 2>/dev/null; then
		echo "pre-commit: $p: gitlink -> ${tip%????????}" >&2
	else
		echo "pre-commit: $p: index busy, gitlink unchanged" >&2
	fi
}

path=""; url=""
while IFS= read -r line || [ -n "$line" ]; do
	case "$line" in
	'[submodule '*) path=""; url="" ;;
	'path = '*) path=$(printf '%s' "${line#path = }" | tr -d '\r') ;;
	'url = '*) url=$(printf '%s' "${line#url = }" | tr -d '\r') ;;
	esac
	if [ -n "$path" ] && [ -n "$url" ]; then pin "$path" "$url"; path=""; url=""; fi
done <.gitmodules
exit 0
```

One `ls-remote --symref --heads` per submodule yields both the default branch
and every branch tip, so rules 1-3 cost a single round trip. `update-index
--cacheinfo` is used rather than `git add -f` because the sha is already proven
by `ls-remote`; `git add -f` would re-read the working tree, which is exactly the
unpublished-commit case rule 2 exists to refuse.

## Installing it across a fleet

Resolve the destination, never assume `.git/hooks`:

```sh
git -C <repo> rev-parse --git-path hooks     # honours core.hooksPath (.githooks)
```

A repo that already carries a foreign `pre-commit` must be inspected, not
overwritten: the fleet may already have a richer hook (detached-HEAD guard,
fetch-first pinning) that only needs the pin-resolution fix. Hooks are tracked
files under `core.hooksPath=.githooks`, so installing one shows as a modified
file in every repo - say so, and do not leave `.bak` copies in 18 trees when git
history already holds the original.

## Repairing a parent push that aborted

Symptom: `push --recurse-submodules=on-demand` stops with `changes that can not
be found on any remote` and names the offending paths. Repair order matters:

1. `git -C <sub> push -u Source <branch>` for each named submodule - publish the
   commits the parent already points at.
2. Push submodules before parents in general, deepest path first, so no parent
   ever publishes a gitlink whose child is not yet on its remote.
3. `git push` the parent; it now fast-forwards normally.

## Pitfalls

- **Git exports `GIT_DIR` to hooks.** Without `env -u GIT_DIR -u GIT_WORK_TREE
  -u GIT_INDEX_FILE`, every `git -C <sub> rev-parse HEAD` resolves to the PARENT
  repo, so the hook stages the parent's own commit sha into every gitlink -
  accepted by `git add`, wrong, and silent. It also makes a hook's own
  "working tree at <sha>" diagnostics print the parent's HEAD.
- **`pre-commit` never runs on an empty index.** `git commit` aborts first
  (`nothing added to commit`), and Save-style committers (`git gcommit`) bail
  even earlier with `No staged changes found`. For that flow put the same
  script BEFORE the committer in the alias
  (`!sh .githooks/sync-submodules ; <committer> ...`) and keep the hook for
  plain `git commit`.
- **Verify the tree, not the stat.** Under `ignore = all`, `git show --stat`
  reports `1 file changed` for a commit that moved six gitlinks.
- **`git checkout -- .gitmodules` can merge submodules.** In a superproject
  whose `core.hooksPath` hooks run `git submodule update --recursive --merge`,
  restoring that one file triggers them; use
  `git -c core.hooksPath=/dev/null checkout -- .gitmodules`.
- **A no-op run is the only cheap proof.** Run the installed hook by hand in a
  repo whose pointers are already pushed: it must print nothing and stage
  nothing. A hook that stages on every commit is resolving the wrong sha.
