# Workspace commit hygiene

Two behaviours in this workspace corrupt or absorb work between the edit and the
commit.

## The edit pipeline normalises prose punctuation

Writing a file can rewrite em dashes and ellipses to ASCII across the WHOLE
file, not just the lines changed. A three-line edit to a prose-heavy file (i18n
bundles, docs, long comments) then stages hundreds of unrelated line changes,
and a commit that claims one feature carries a punctuation regression.

Detect before committing:

```sh
git diff --numstat HEAD -- <file>   # add/remove counts far above the edit
git diff HEAD -- <file> | grep -c '^[-+].*[^ -~]'   # non-ASCII line churn
```

Restore the untouched lines from the parent. This is a MOVE of the parent's
bytes, not a rewrite:

```python
import subprocess
parent = subprocess.run(['git','show',f'HEAD:{path}'],capture_output=True,text=True).stdout.splitlines(keepends=True)
norm = lambda s: s.replace('\u2014','-').replace('\u2013','-').replace('\u2026','...')
pmap = {}
for line in parent:
    pmap.setdefault(norm(line), line)
cur = open(path, encoding='utf-8').read().splitlines(keepends=True)
open(path,'w',encoding='utf-8').write(''.join(pmap.get(l, l) for l in cur))
```

Re-runnable: `scripts/restore-normalised-punctuation.py <rev> <file>...` applies
exactly this restore and prints the restored-line count per file.

Then re-stage and confirm `git diff --numstat HEAD -- <file>` matches the edit
you meant. New prose should match the file's punctuation; the pipeline will
flatten it again on the next write, so restore it in the same commit. For a
literal the UI renders, build the glyph from its code point
(`String.fromCharCode(0x2014)`) so a later edit cannot silently change what is
displayed.

## An external auto-committer sweeps the tree mid-session

`git status` printing clean does not mean "my edits are uncommitted" - a
background committer can commit them with a generated message while work is in
progress. Before committing, read `git log --oneline -5` and
`git show --stat HEAD`; if the files are already in a commit you did not author:

- `git reset --soft HEAD~1` keeps everything staged so the commit can be split:
  unstage files that were already dirty before the task, write the real message.
- Leave a pre-existing dirty file out of the commit (`git reset HEAD -- <path>`)
  and keep it as an unstaged modification, as it was found.
- Before a rebase with such a file present, `git stash push -- <path>`, rebase,
  then `git stash pop`; rebase refuses on a dirty tree.

If the sweep also reformatted prose, run the punctuation restore above before
committing, or the feature commit inherits the churn.
