# Doc-rewrite waves

- **A doc-rewrite child can smash an entire table onto ONE physical line with
  literal `\n` escapes - verify row structure after the wave and restore from
  HEAD, not the index.** The signature: `grep -c '\n  |' <file>` > 0, or a max
  line length in the 5-digit range
  (`awk '{print NR": "length($0)}' <file> | sort -t: -k2 -rn | head`). The
  corruption is usually STAGED - `git checkout -- <file>` alone does NOT fix it
  because checkout restores from the INDEX, which still holds the corruption;
  unstage first (`git reset HEAD -- <file>`) then checkout. Before restoring,
  `git log --oneline -- <file>`: the child's intended fixes may already be
  committed separately (auto-commit), making a HEAD restore lossless. After the
  restore, verify escapes == 0, max line length back to normal, prettier passes.
  The child's completion summary can itself arrive truncated mid-sentence - it
  is evidence of neither file health nor corruption; the on-disk row structure
  is the only truth.

- **Standing rules for subagent deliverables - state them verbatim in every
  brief:** (1) deliverables go ONLY into the repo's notes taxonomy (e.g.
  `.hermes/notes/<category>/`), never into any scratch dir - the only scratch is
  the repo's gitignored temp dir and the session scratch tree. (2) External
  documents are ADAPTED, never copied - distill the source into ORIGINAL prose
  in the repo's voice, re-deriving any sketches; pasting source sections or code
  blocks verbatim is a violation ("I said rewrite, not copy over"). (3) Zero
  local absolute paths in any deliverable - scrub home- or volume-style absolute
  paths to generic phrasing.
