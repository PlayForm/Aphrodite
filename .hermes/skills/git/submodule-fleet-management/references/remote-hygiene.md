# Fleet remote hygiene: worked recipes

Reference for SKILL.md ("Repairing remotes fleet-wide"). Each item is a worked
instance of a rule; the rule itself lives in SKILL.md. All commands are
byte-stable.

## The empty-Parent-remote bug, fully

The repo-fleet remote setup is scripted: machine-local fleet wrapper scripts
(original path omitted) call `Fn/Configure/{Remote,Fetch,Branch}.sh` plus
`Fn/Cache.sh`. Work in the canonical originals (the call target); `Fn/Cache.sh`
exists as a DUPLICATE in both trees - patch BOTH copies or one keeps the bug.

Mechanism of the bug: `gh repo view --json parent` emits JSON `null` for
non-forks. An empty failure branch makes `Parent="$OwnerParent/$NameParent"` =
`"/"`, which passes `[ "$Parent" != "null/null" ]`, and git records a host-only
remote (`ssh://git@github.com/.git`).

Failure branches (Cache.sh): `OwnerParent="null"` / `NameParent="null"`.

Guards (every guard checks BOTH parts non-empty AND non-null):

```sh
[ -n "$OwnerParent" ] && [ "$OwnerParent" != "null" ] && [ -n "$NameParent" ] && [ "$NameParent" != "null" ]
```

Fetch.sh: fetch `Parent` only when `git remote get-url Parent` returns
non-empty.

Any `git remote add <name> "$(...)"`: capture the substitution, guard non-empty,
and `git remote remove <name>` before `add` (avoids duplicate-add errors too).

## Sweeping already-broken repos

Normalize every remote URL with `sed -E 's#\.git$##; s#/+$##'` and remove any
that collapse to host-only or empty: `ssh://git@github.com`, `git@github.com:`,
`https://github.com`, `http://github.com`, empty. Legit upstream Parents (e.g.
ohmyzsh/ohmyzsh) survive.

Confirm fork status via
`gh api repos/<owner>/<repo> --jq '.fork,.parent.full_name'`: `fork=false` means
remove a stray `Parent` remote outright.

## macOS bash 3.2: no `mapfile`, pipe-subshell counters vanish

macOS bash 3.2 has NO `mapfile`/`readarray`, and counters inside `find | while`
pipe subshells vanish (everything reports 0). Use file-based loops:

```sh
find ... > list
while IFS= read -r g; do ...; done < list
```

## Functional test (non-fork)

Throwaway `git init` dir with no remote: `gh repo view` fails → Cache.sh must
yield `OwnerParent=null NameParent=null`; run Remote.sh → `git remote -v` must
show only `Source`; Fetch.sh must exit 0. Proves the guard without touching a
real repo.

## Repos that have moved (GitHub redirects)

A renamed/transferred repo keeps working: GitHub answers the old path with a
redirect, so `fetch`, `push` and `ls-remote` all succeed and the only symptom is
`remote: This repository moved. Please use the new location:` on **push**. A
fleet whose `Source` URLs still name the old org is one transfer away from
confusing failures (and a `Source` URL in a foreign org looks like a mistake
when it is only a stale path).

Detect it with the authenticated API, per remote:

```sh
gh api repos/<owner>/<repo> --jq .full_name     # prints the canonical owner/repo
```

Then rewrite in the SAME style as the existing URL and confirm the re-scan is
clean:

```sh
git -C <repo> remote set-url Source "ssh://git@github.com/<new-owner>/<new-repo>.git"
```

Two detection traps, both of which report "nothing moved":

- **`git ls-remote` follows redirects silently** - the notice only appears on
  `push`, so a scan built on `ls-remote` proves nothing.
- **Unauthenticated `api.github.com` returns `429`** under load, which is
  indistinguishable from `404`/no-move unless you branch on the status code.
  Only `301`/`302` mean moved; `gh api` is authoritative and also sees private
  repos.

Verification that actually settles it: re-run the scan (expect zero moves) and
`git -C <repo> push --dry-run` on a sample - the redirect notice is gone.
Rewriting a URL does not disturb remote-tracking refs, because the remote NAME
is unchanged.

**`git submodule sync` UNDOES an ad-hoc `set-url`.** `sync` copies `.gitmodules`
urls into each repo's config, so a fleet rewritten with `git remote set-url`
while `.gitmodules` still names the old path silently reverts on the next sync
pass - and a repo whose `Sync.sh` step runs before anything else reverts it
immediately. Treat `.gitmodules` as the single source of truth: fix the url
there first, then `git submodule sync --recursive`, then assert the two agree
before believing the rewrite landed.

```sh
git config -f .gitmodules --get-regexp '^submodule\..*\.url$'   # canonical
git -C <sub> config --get-regexp '^remote\..*\.url$'            # actual
```
