# Completion evidence and verification

- **Keep progress in the repo planning archive** (`.hermes/notes/` - the
  Aphrodite family convention; confirm with `git check-ignore -v` before
  choosing a directory, since creating the wrong dir leaves an unignored
  directory the auto-committer can sweep) as a plan file: checkboxes per phase,
  updated after each wave, so the next session resumes from the topmost
  unchecked task. Never /tmp - the plan file is what the next session resumes
  from. The archive may be gitignored by design (`git check-ignore -v <path>`
  confirms): its edits never appear in `git status`/`git log` - an empty diff is
  the expected state, not evidence of a lost write. A single long-running
  verification (CI release poll, installer e2e) is a valid one-child delegation:
  dispatch it, do not await it, let its result re-enter when done; the child
  must run the poll as a BOUNDED FOREGROUND command
  (`gh run watch <id> --exit-status`, falling back to a 30s `gh run view` poll
  loop) - never a background process: a subagent-owned background process is
  KILLED when the child exits (CLAIM), its completion never reaches the parent,
  and the task returns "awaiting notification" incomplete with zero verification
  done.

2. **Validation pair (read-only).** Two children, each owning a DISJOINT slice
   of the issue's claims (e.g. one takes the Python/runtime side, the other the
   scripts/docs/Rust side). Contract in every task: read-only - no repo edits,
   no git operations; verdict per claim as valid / invalid / partially-valid
   with line-numbered evidence, root cause, and a concrete fix proposal naming
   the exact file+function it would touch; return structured JSON (an
   output_schema makes the reports comparable across the pair).

3. **Reverify wave (standing default): a final READ-ONLY verification pair after
   all fix waves land.** When the user asks to "reverify everything
   extensively", dispatch one pair with a code/state split: agent A re-runs the
   entire test ladder (plain + env-variant) against the final committed tree,
   structurally spot-checks every task's fix in the code, and re-checks the
   defensive items; agent B verifies git state (exact commit lineage, clean
   tree, HEAD matches tree, no stray worktrees/branches), the removals, the
   planning archive's verdicts against the code, and the credit trail. Both are
   read-only - no edits, no commits, no remote contact. A reverify child that
   dies on 429 with its suite results in the transcript still counts: parent
   re-runs only the undelivered items.

4. **"Research more" = additional read-only pairs, not a fix wave.** When the
   user declines the fix and asks to deepen the investigation ("no hotfix yet,
   research more", "find more issues like that"), dispatch further disjoint
   READ-ONLY pairs before any implementation: a history/audit pair (git-log the
   bug's introduction, grep released tags, enumerate the bug class), a
   fix-design pair (candidate matrix x pinned-test constraints, regression-test
   spec, downstream coupling audit), an empirical battery pair (probe the built
   artifact with a broad payload battery and score verdicts), a system audit
   pair (map the whole pipeline, spec the ideal behavior per type). Give each
   pair a shared report-naming scheme in the repo notes archive (e.g.
   `ISSUE-<N>-AUDIT.md`, `-FIXDESIGN.md`, `-PREVIEW-BATTERY.md`). The parent
   VERIFIES the children's factual claims against the tree (grep the file:line,
   run the repro, read the workflow's actual gates) before reporting them as
   findings - a research child's "stale config claim" or "workflow discrepancy"
   is a hypothesis until the parent confirms it on disk. Do not implement
   anything in this mode; the fix wave is a separate later dispatch after the
   user approves a scope.
