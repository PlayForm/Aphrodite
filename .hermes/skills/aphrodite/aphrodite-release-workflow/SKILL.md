---
name: aphrodite-release-workflow
description:
    "Use when releasing Aphrodite. Canonical version ledger, pre-publish trigger
    audit (Gate R7), publishing gates, artifact contract matrix, release-notes
    standards."
version: 2.3.0
author: Hermes Agent
license: MIT
platforms: [macos]
category: aphrodite
category_taxonomy: aphrodite/aphrodite-release-workflow
date: 2026-09-25
metadata:
    hermes:
        tags:
            [
                aphrodite,
                release,
                gates,
                version-ledger,
                crates-io,
                release-notes,
            ]
        related_skills:
            [
                aphrodite-boundaries,
                aphrodite-orientation,
                aphrodite-release-flow,
            ]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
        - PlayForm/Aphrodite-Hermes
    branches:
        - Development
        - Current
    runtime_modes:
        - source
        - installed
owns:
    - Version ledger (canonical 5 rows)
    - Artifact contract matrix
    - Publishing gates (Gate R7 trigger audit + 4-event publishing separation)
    - Release-notes standards + documentation lint
    - Headroom fork crate publishing (references/headroom-publish.md)
depends_on:
    - aphrodite-boundaries (stop conditions, approval boundaries, git repair
      taxonomy)
    - aphrodite-orientation (mandatory preflight before any mutation)
    - aphrodite-release-flow (promotion/hotfix/tag/sync ceremony - the gates
      below are its checks)
supersedes: none
verification:
    source_of_truth:
        - Workflow files at the exact release commit
          (.github/workflows/Publish.yml, Build.yml)
        - Version manifests (crates/aphrodite/Cargo.toml,
          crates/aphrodite-hermes/Cargo.toml, plugins/aphrodite/plugin.yaml,
          plugins/aphrodite/BINARY_VERSION, package.json, README.md)
        - crates.io index
          (https://index.crates.io/ap/hr/aphrodite-headroom-core)
mutation_level: publish
---

# Aphrodite Release Workflow

Canonical owner of the release **gates**; the promotion/hotfix/tag/sync
**ceremony** is owned by `aphrodite-release-flow` (Gate R7 and the publishing
separation are referenced from there, never duplicated). This skill's file
writes are documentation only; every release mutation it gates runs under a
human approval boundary.

## When to Use

- Before any version bump, tag, artifact publish, or registry publish: verify
  the version ledger, audit tag triggers, validate the artifact contract.
- Writing or auditing release notes (live or retrospective mode).
- Publishing the owned `aphrodite-headroom-core` fork crate.

## Orientation gate (mandatory)

No mutation before this gate: run the 5 read-only commands from
`aphrodite-orientation` (root, branch, status,
`git submodule status --recursive`, remotes). Capture `HEAD` and the remote tip
first (`git rev-parse HEAD; git ls-remote origin <branch>`): the external
auto-committer sweeps working-tree changes, so `git status` alone is not stable
evidence. Stop if root/branch/submodule state is not as declared in scope.
Stop/recovery rules: `aphrodite-boundaries`.

## 1. Version Ledger (canonical, 5 rows)

The binary release version, the plugin package version, and `BINARY_VERSION` are
**three different values with three different owners** - never one generic
"version bump." The canonical 5-row ledger, the authority-path map with
2026-09-25 snapshot values, and the ledger rules live in
`references/version-ledger-authority.md`; the mirror rows in
`.hermes/governance/VERIFICATION-MATRIX.md` are owned here - keep them mirrored.
Snapshot values are **evidence, not authority**: re-derive every row from its
authority path at release time (known drift case `a81acab6`: `package.json`
lagged at `1.4.6` vs `1.5.0`).

### Ledger rules (summary)

- **`Development` carries `published + 1` by design.** The tree's version is one
  release ahead of the registry because `Development` is where the next release
  is prepared, and it stays there until the promotion runs. A tree at `1.8.0`
  against a `max_version` of `1.7.0` is the expected state, not drift: never
  "sync" it down to the published number, never skip past an unreleased one to
  the next, and never bump again because a previous bump was not yet published.
  Re-derive from the registry
  (`curl -A <ua> https://crates.io/api/v1/crates/<crate>` → `max_version`),
  never from the tree.
- **The promotion is not a local step.** `Development` → `Current` runs in a
  separate checkout of the same repository on `Current`
  (`~/Developer/Application/PlayForm/Aphrodite-Release/` on the maintainer's
  machine) and is normally triggered from a different machine. Its absence on a
  development machine means nothing: no tagging, no transplant, and no
  `BINARY_VERSION` bump happens in the `Development` checkout.
- **Local bump safe; public pointer never early.** Ahead of the tag, a local
  `BINARY_VERSION` bump is safe when the referenced binaries exist locally. At
  **tag time** "bump LAST": a `BINARY_VERSION` naming a not-yet-existing release
  errors on every download; `_check_version_published` warns before
  `download.sh` - treat that warning as a hard stop. On `Development` this row
  is therefore expected to name the **previous** release; equality with the
  crate version is a `Current`-at-tag-time condition.
- **Two version tracks, never conflated:** binary `1.6.x` (parent crates +
  `package.json` + README badge) vs plugin `2.2.x` (`plugin.yaml`); separate
  ceremonies, separate repos.
- **Bump together (binary track):** both parent crates + `aphrodite-hermes` dep
  pin + `package.json` in one ceremony (`cargo check` fails otherwise); then
  `plugin.yaml` + `install_message` + README badges; then `BINARY_VERSION` LAST.
  `aphrodite-release-flow` executes this order; this ledger is the check.
- **Never reuse a claimed version:** check the registry before claiming (section
  3); a burned crates.io version is gone forever.

## 2. Pre-Publish Trigger Audit - Gate R7 (mandatory before ANY tag)

Rule: inspect the actual workflow at the exact commit to be tagged, build a
trigger table, never trust remembered or documented behavior. The `if:`
conditions at the tag commit are the behavior, not the docs.

Resolution of C-002: one release document claimed `Publish.yml` only publishes
crates after a deliberate `workflow_dispatch` and that a plain tag push triggers
only Build.yml's GitHub Release artifacts. That was **false at commit
`a81acab6`**: a plain `Aphrodite/v*` tag push reached `cargo publish` for
`aphrodite` and `aphrodite-hermes` directly (publish steps carried
`|| startsWith(github.ref, 'refs/tags/Aphrodite/')`). **At `677a7b3` the chain
was restructured**: the tag push now starts Build.yml only; Publish.yml follows
via `workflow_run` on Build `completed` - every job gated
`conclusion == 'success' && head_branch startsWith 'Aphrodite/v'`, checkouts
pinned to the tag - and `cargo publish` for `aphrodite` and `aphrodite-hermes`
runs there (publish steps carry
`startsWith(github.event.workflow_run.head_branch, 'Aphrodite/v')`). Only
`aphrodite-headroom-core` is never CI-published: its step `if` names
`workflow_dispatch && inputs.publish_crates`, unreachable under the
`workflow_run`-only `on:` (the dispatch input is gone). A tag push is still a
publish event - never build-only, and publishing cannot race or precede the
build. Re-audit at the tag commit:
`grep -nE 'workflow_run|head_branch' .github/workflows/Publish.yml`; worked
trigger table + environment/Finalize/Test-job notes:
`references/gate-r7-trigger-audit.md` (evidence, not a substitute for the
audit).

### Gate R7 template (the ceremony runs this; definitions owned here)

**Read:** workflow files at the intended release commit
(`.github/workflows/*.yml`); trigger clauses for tag push, push branch,
`workflow_dispatch`, `workflow_call`, `workflow_run` (Build -> Publish
chaining). **Record:** workflows triggered by this tag; jobs publishing GitHub
assets; jobs publishing crates/packages; required secrets and manual inputs.
**Pass:** the release owner has explicitly accepted every triggered side effect.
**Stop:** any unexpected publish job is reachable from the tag.

### Notes that gate behavior

- Secrets: `CARGO_REGISTRY_TOKEN` (crates.io) + default `GITHUB_TOKEN`; no
  manual inputs - the `publish_crates` dispatch input is gone (677a7b3); Publish
  is `workflow_run`-chained on Build `completed` (jobs gated
  `conclusion == 'success' && head_branch startsWith 'Aphrodite/v'`). Named,
  never echoed.
- The tag push has no already-published version check: a re-publish errors red,
  a never-published version IS published by the tag push alone.

## 3. Publishing Separation - 4 Irreversible Events

Separate these four events; never combine them in one opaque script invocation.
`cargo publish` and a registry package version are **irreversible** (never reuse
a burned version); a GitHub release body is amendable - the gates reflect that
difference.

**Re-tagging is a deliberate owner decision, not an automatic taboo.** The tag
is immutable as the historical record of what shipped, but when release content
moves AFTER a tag was pushed (fmt alignment, hooks, docs, a re-run's second
SHA256SUMS), the release owner may authorize re-tagging at the new Current tip
to re-fire the whole Build -> Publish chain with the new content. This is a
distinct path from a hotfix: same version, same release, but deliberately
re-issued because the tag did not carry the final content. It requires: (1)
explicit owner authorization ("re-tagging is not prohibited" - the default is
HOLD, not refuse), (2) the crates version still free (a publish that 403'd
before upload leaves it free; a publish that succeeded burns it - then release
the next number, never re-tag), (3) recreate the tag at a Current tip carrying
the full intended content, delete remote+local first, push, and confirm Build
re-fires. The user's standing position: re-tagging is permitted when it triggers
the whole CI workflow with all the new changes.

**crates.io may enforce Trusted Publishing per crate - a token alone then
403s.** A publish step failing
`403 Forbidden: New versions of this crate can only be published using Trusted Publishing`
means the crate requires OIDC trusted publishing and `CARGO_REGISTRY_TOKEN` is
no longer sufficient. Distinguish the two 403 classes by the message body:
`authentication failed` = stale/expired token (refresh the secret);
`can only be published using Trusted Publishing` = enforcement (configure the
crate's trusted publisher mapping on crates.io, or the publish stays red no
matter how fresh the token). Both look identical in a bare `cargo publish` error
line, so read the full body before re-running.

1. **Create the release-sync commit**
2. **Create and push the immutable tag**
3. **Publish or attach binary artifacts**
4. **Publish immutable registry packages**

Every irreversible event requires ALL of:

- **Identity confirmation** - operator, repo, branch, remote vs scope
  (orientation output).
- **Version availability check** - number not live:
  `curl -A <ua> https://crates.io/api/v1/crates/<crate>` → `max_version`; index
  = first 2 / next 2 chars of the crate name
  (`https://index.crates.io/ap/hr/aphrodite-headroom-core`); tag not pushed
  (CLAIM - no probe in source).
- **Intended artifact/package list** - exact assets/packages this event
  publishes (section 4 matrix; section 2 trigger table).
- **Trigger audit** - Gate R7 at the exact commit (section 2).
- **Explicit human approval** - readiness never authorizes an external side
  effect (`aphrodite-boundaries`); pause with the template below.
- **Post-event consumer verification** - consumer's view: binary `--version`,
  plugin load, download resolution, registry index serving the new version.

### Finalize child-push failure - the manual-fallback loop (recover, don't re-tag)

Build.yml's Finalize step pushes the in-tree `SHA256SUMS.txt` commit to the
CHILD plugin repo with `PLAYFORM_RELEASE_PAT` (a Release-environment secret).
When that push fails (auth, expired PAT), Build concludes `failure` and Publish
(workflow_run, gated on `conclusion == 'success'`) is SKIPPED - crates never
publish. Recovery sequence, in order:

1. **Manual fallback replicates Finalize via SSH:** generate `SHA256SUMS.txt`
   exactly as Build.yml does (download the per-target `SHA256SUMS-<t>.txt`
   assets from the release, assemble with `BINARY_VERSION:` header +
   `# GENERATED BY` line), commit + push to the child `Current`; create the
   plugin tag (`v2.2.x` scheme); THEN bump `BINARY_VERSION` in the child and
   float the parent gitlink to that child commit. `BINARY_VERSION` bumps LAST,
   after the release assets exist.
2. **Re-run Build's failed job** (`gh run rerun <build-run> --failed`) so
   Finalize no-ops: its step is idempotent (`git diff --cached --quiet` ->
   "nothing to commit") when the child already carries the sums, so the re-run
   passes WITHOUT the PAT. A cancelled `workflow_run` Publish run can also be
   restarted directly with `gh run rerun` once Build is green.
3. **Never leave the child ahead of the tag's gitlink when re-running**
   Finalize: the step checks out the child at the TAG gitlink and generates the
   sums into the working tree before `git checkout Current` - if a manual
   fallback pushed child commits beyond the gitlink, that checkout fails with
   "your local changes ... would be overwritten". Rewind the child to the tag
   gitlink (revert the fallback commits - reverts, never force-push/rewrite) so
   the re-run's checkout is a no-op, then let Finalize do its own push.
4. **Before any consumer-facing claim, check the child tree is
   self-consistent:** `BINARY_VERSION` file == `SHA256SUMS.txt` header == the
   release being tagged. The strict `download.sh` (mandatory in-tree sums)
   REFUSES installs when the file says 1.6.4 but the sums say 1.6.5 - a rewind
   that undid the BINARY_VERSION bump recreates exactly that trap.

### Gitlink-bump job non-fast-forward - expected, not a release failure

`Publish.yml`'s `Bump plugin submodule gitlink` job commits on the tag's
**detached HEAD** and pushes to `Current`. When `Current` already carries a
gitlink float for the same child commit (the normal case - `BINARY_VERSION` is
bumped LAST, and that commit is what gets floated), the job's commit sits behind
`Current` and the push is rejected `non-fast-forward` / "pushed branch tip is
behind its remote counterpart".

The publish jobs have already succeeded by then, so the run is red while the
release is complete. Re-running the job cannot help - it rebuilds the same
behind-tip commit. Verify the intent instead: `Current`'s gitlink equals the
child commit whose `BINARY_VERSION` and in-tree `SHA256SUMS.txt` header both
name the released version. If it does, record the job as redundant.

```text
Ready for approval:
- Current commit: <sha>
- Proposed tag: <tag>
- Plugin commit: <sha>
- Expected triggered workflows: <list>
- Expected external publications: <list>
- Verification gates passed: <list>
- Known degraded conditions: <list or none>
```

## 4. Artifact Contract Matrix

Consumer paths are the ground truth for what a release must ship. **Consumer
download names must match published release assets exactly**; the **installer
must not fail if an optional artifact is absent** (degrade with a warning -
"degrade", not fail-closed). Build.yml stages per target:
`aphrodite-<target>[.exe]`, `libaphrodite_hermes-<target>.{so,dylib,dll}`,
`SHA256SUMS-<target>.txt` (4 targets × 3 = 12 assets; `Finalize` enforces all
12). Download base URL:
`https://github.com/PlayForm/Aphrodite/releases/download/Aphrodite/v{version}`.
Consumer-path matrix (macOS setup, plugin loader, Windows setup, Linux setup) +
clean-install simulation: `references/artifact-contract.md`.

### Verification before tag publication

A successful build must not become a failed first-run setup; verify the asset
list against the live release:

```bash
gh release view "Aphrodite/v<version>" --repo PlayForm/Aphrodite --json assets \
	-q '.assets[].name' | grep -E 'aphrodite-|libaphrodite_hermes-|SHA256SUMS-'
```

Every consumer-required name must appear in the asset list. `BINARY_VERSION` is
NOT bumped until this passes (ledger rule + release boundary in
`aphrodite-boundaries`).

## 5. Release Notes - Content Standards

Every release MUST include Summary, Changes, Infrastructure (live) or
Verification (retrospective), What Ships, and Links. Template:
`.hermes/release/RELEASE-TEMPLATE.md` (retrospective never claims to have
rebuilt or retested a shipped release).

- Drafts in `.hermes/release-notes/` (`vNEXT-draft.md`,
  `headroom-fork-vNEXT-draft.md`); stage the final file and verify it is
  committed - it can drop out between `git add` and commit.
- Live mode: real `### Infrastructure` with commands you actually ran.
  Retrospective: `### Verification` (commit range, diffstat) - never re-test.
- `{PENDING}`, `{VERSION}`, `{PLUGIN_VERSION}`, `DO NOT PUBLISH` are draft
  placeholders - never publish a note still containing `{PENDING}`.
- Headroom-fork notes: retrospective, separate; fork scheme `aphrodite-vX.Y.Z`,
  package `aphrodite-headroom-core`.
- **What Ships** = full fixed 4-target matrix, never a snapshot; never write "no
  Windows release" - the slow Windows leg is a timing race (CLAIM) and
  `Finalize` fails the release if the matrix is incomplete.
- Credit: `Co-authored-by: Name <email>` trailers; `Fixes #N` in the change
  bullet/commit.
- Never ship a bare compare link with zero description. UNKNOWN - reason not
  stated.
- Never use backticks with `gh release create --notes` - the shell interprets
  them as command substitution. Always `--notes-file` with a heredoc (scratch in
  `.hermes/tmp/`, never `/tmp`). Template + glob attach:
  `references/release-notes-template.md`.

## 6. Documentation Lint (release docs)

Every release-facing document (this skill, `aphrodite-release-flow`,
`RELEASE-TEMPLATE.md`, draft notes) passes this checklist before a release
claim:

- Exactly one `status` field; every `deprecated`/`archived` document names a
  successor; no active skill references an archived skill without a **Historical
  only - do not execute** label.
- Every mutation command appears in a step with `Preconditions`, `Verify`,
  `Stop if`, `Recovery`; line numbers are observational evidence, never durable
  coordinates.
- Every threshold labeled live-read, default, or test fixture; every env var has
  a consumer status (active, inactive, removed); every branch mention declares
  its scope.
- Every release action has a human-approval boundary (section 3); no secret-like
  variable in sample commands (`CARGO_REGISTRY_TOKEN` named, never echoed).
- Release-specific: version claims resolve to the ledger (section 1) - no orphan
  numbers; artifact names match Build.yml staging names; trigger claims point at
  Gate R7 (section 2) with "re-verify at the tag commit"; no
  `{PENDING}`/`DO NOT PUBLISH` in anything publishable; README badge values
  match their ledger authority.

## 7. Headroom Fork Crate Publishing

The owned fork crate `aphrodite-headroom-core` is published from
`vendor/headroom/crates/headroom-core/Cargo.toml`; parent pin
`crates/aphrodite/Cargo.toml` line 55 (observational, re-derive live:
`package = "aphrodite-headroom-core", version = "0.1.2"`; `0.1.3` planned next -
CLAIM). Publish is `workflow_run`-chained on Build (a tag push never starts it
directly), versions immutable, CI publishes the **parent-recorded gitlink
tree**, not the local submodule HEAD. Full evidence note + checklist:
`references/headroom-publish.md`.

Trap: a stale fork version looks "already published", so CI skips the publish -
compare the fork tree, never just the version number (1.5.0 case in
`references/headroom-publish.md`). Fork version authority: fork crate
`Cargo.toml` `version`

- parent pin (line 55) - move together in one ceremony; never one alone. The §1
  ledger's 5 rows are unchanged by the fork; never reuse a burned version.

## Related

`aphrodite-release-flow` (ceremony; never duplicated), `aphrodite-boundaries`
(stop/recovery, approval boundaries, failure policy), `aphrodite-orientation`
(preflight). `.hermes/governance/VERIFICATION-MATRIX.md` (mirror ledger; owned
here), `.hermes/release/RELEASE-TEMPLATE.md` (notes contract). References:
`references/version-ledger-authority.md`, `references/gate-r7-trigger-audit.md`,
`references/artifact-contract.md`, `references/release-notes-template.md`,
`references/headroom-publish.md`.

## Claim-to-Test Matrix

| Claim                                                               | Evidence source                                                                                                                                                         | Test                                                                                               | Pass condition                                                                                                                                                                    | Failure response                                                                                                                                                             |
| ------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ledger rows match their authority manifests                         | `crates/aphrodite/Cargo.toml`, `crates/aphrodite-hermes/Cargo.toml`, `plugins/aphrodite/plugin.yaml`, `plugins/aphrodite/BINARY_VERSION`, `package.json`, README badges | Read each authority path at release time                                                           | Each row equals its authority (1.4.6-vs-1.5.0 lag = known failure)                                                                                                                | Fix the manifest before claiming; report the drift                                                                                                                           |
| Tag push side effects are exactly as audited                        | Workflow files at the exact tag commit                                                                                                                                  | Gate R7: build the trigger table from the actual files                                             | Only accepted jobs reachable from the tag                                                                                                                                         | Change the workflow or halt the tag                                                                                                                                          |
| Tag push reaches `cargo publish` for `aphrodite`/`aphrodite-hermes` | Publish.yml publish-step `if:` conditions                                                                                                                               | `grep -nE 'workflow_run                                                                            | head_branch' .github/workflows/Publish.yml` at the tag commit                                                                                                                     | Both publish steps carry `startsWith(github.event.workflow_run.head_branch, 'Aphrodite/v')` and `on:` is `workflow_run` on Build `completed` - or audit table records change | Accept the side effect explicitly or halt the tag |
| `aphrodite-headroom-core` is never published by a tag push          | Publish.yml Publish-Headroom-Core step                                                                                                                                  | Read the publish-step `if:` at the tag commit                                                      | publish-step `if:` names `workflow_dispatch && inputs.publish_crates` - unreachable under the `workflow_run`-only `on:` (input gone at 677a7b3); headroom-core never CI-published | Tag-reachable headroom publish = unexpected side effect - stop                                                                                                               |
| Consumer download names match release assets                        | Build.yml staging names + download.sh/download.ps1 asset names                                                                                                          | `gh release view "Aphrodite/v<ver>" --json assets` vs section 4                                    | Every required name present (12 assets)                                                                                                                                           | Do NOT bump `BINARY_VERSION`; fix artifact build/attach                                                                                                                      |
| Missing optional asset degrades, never bricks setup                 | `download.sh` SUMS path, `setup/dylib.rs` optional arm                                                                                                                  | Simulate a missing `SHA256SUMS-<target>.txt` and a missing `libaphrodite.dylib` in a clean install | Warning + continue; setup completes                                                                                                                                               | Fix the consumer script; re-run the simulation                                                                                                                               |
| Proposed registry version is available                              | crates.io index/API                                                                                                                                                     | `curl -A <ua> https://crates.io/api/v1/crates/<crate>` / index URL                                 | `max_version` (or `vers`) does not contain the proposed number                                                                                                                    | Claim the next number; never re-publish                                                                                                                                      |
| Release note is publishable                                         | Draft file                                                                                                                                                              | Grep for `{PENDING}` / `DO NOT PUBLISH` / bare compare link                                        | Zero matches; Summary + Changes present                                                                                                                                           | Fix the note before publish                                                                                                                                                  |
| Every irreversible event pauses for human approval                  | This skill + `aphrodite-boundaries`                                                                                                                                     | Dry-run the 4-event separation with a simulated ceremony                                           | Workflow halts at each `Ready for approval` boundary                                                                                                                              | Enforce the gate; never chain events in one script                                                                                                                           |
| Fork delta is carried into every release                            | `git -C vendor/headroom log <last-published-commit>..HEAD` + `vendor/headroom/RELEASE-CYCLE.md`                                                                         | Step I5 fork-delta check (`aphrodite-release-flow`)                                                | Delta = 0, or fork crate + parent pin bumped together and fork tag exists before dispatch                                                                                         | Publish the fork with the release; never ship a stale fork version (1.5.0 trap)                                                                                              |
