# Ownership and scoping

- **Disjoint file ownership is the hard constraint.** Every child task names the
  exact files it may create/modify and forbids anything else ("this task owns
  crates/aphrodite/src/x.rs ONLY"). Two children editing the same file is the
  one failure mode that breaks a parallel wave. Never parallelize the shared
  files (workspace manifests, .gitmodules, directory renames) - do those
  yourself first, verify, then fan out. When two tasks both need the same
  integration file (e.g. a CLI main.rs), split ownership: one child owns the
  shared file and its wiring, the other exposes only the library API and is told
  "do NOT touch main.rs/lib.rs - the orchestrator wires the CLI after the wave
  lands"; you integrate between waves. Consumers of a new API (integration
  tests, fixtures, installers) go in a LATER wave than the API's creators - run
  in parallel they compile against the old tree and fail.

- **Pair-shaped waves are the standing default.** Dispatch exactly two children
  with disjoint file ownership for a typical phase - one owns the primary
  artifact + its consumer, the other owns the adjacent files/docs. Four is the
  runtime cap, not the default shape; do not fan out more than two unless the
  phase splits into more disjoint chunks (3-4 one-file-owner surfaces - e.g.
  workflows / scripts+crates / root configs is a legitimate three-way wave when
  each surface is internally coherent).

- **Finish the sweep directly, never by more delegation.** Once the parallel
  implementation waves land and are verified, the "proceed until everything is
  done" pass is executed by the orchestrator itself in-session (fixes, wiring,
  docs, CI, probes, archive updates) - no more workers/agents. Children are for
  parallel implementation; finishing touches are single-threaded by preference.

6. **Fold tightly-coupled tasks into ONE pair instead of two.** When an issue
   and a PR (or two listed tasks) touch the SAME files and one claims to fix the
   other, run them as a single pair with the ownership split across the shared
   surface (one agent owns the code fix, the other owns the tests/docs). Two
   separate pairs would double-edit the same file sequentially and force the
   second pair to re-merge the first's work; the validation pair and the fix
   pair both fold the same way. State the fold explicitly in the planning
   archive so the task list stays visibly complete.

7. **End-of-session cleanup scope.** Delete ONLY session-created paths (scratch
   dirs and files, temp branches, worktrees, duplicate clones) - list them with
   mtimes first, and verify pre-existing content in a shared root (e.g. an
   unrelated directory sitting beside the scratch) stays untouched. An explicit
   user cleanup request overrides any standing "keep scratch as evidence"
   default. Symlinked homes resolve scratch and worktree paths to the SAME
   physical directory as their un-symlinked equivalent - a missing directory
   under the doubled path is the symlink expansion, not a vanished tree.

- **Sibling subagents race on shared files even when told otherwise.**
  write_file refuses with `stale_write_blocked` ("modified by sibling subagent
  ... never read it") when the file changed since this task's last read; re-read
  then retry, or use patch for small edits (lenient). The guard has a documented
  kill switch, `HERMES_DISABLE_FILE_STATE_GUARD=1` (process-wide; set in the
  private environment file). Net-new files bypass the guard entirely. CLAIM.

- **Two pairs needing the SAME file for different concerns = sequential waves,
  not a split.** Do NOT split one shared integration file (`__init__.py` shim, a
  manifest) between pair A and pair B - queue pair B and dispatch it only after
  pair A's completion report lands, telling B the file is now free and to
  re-read the on-disk state (do not assume the line numbers you memorized).
  Siblings racing the same file corrupt it even with disjoint intent. CLAIM.

- **AGENTS.md / CLAUDE.md are guard-protected agent-instruction files: a patch
  triggers a per-edit approval prompt; a timed-out prompt blocks ONLY that edit
  ("Silence is not consent"), while sibling patches on the same file in the same
  batch can still land.** Send parent-side map edits (skill lists, version
  lines, doctrine fixes in AGENTS.md) as separate small patches and expect some
  to be blocked when no user is present; never retry a blocked edit via another
  path (terminal, write_file, a reworded patch) - the block is binding. Verify
  which patches landed with a grep and leave the blocked line for the user. Full
  recipe for rewriting a repo skill library with parallel waves: the
  skill-library-refactoring skill.
