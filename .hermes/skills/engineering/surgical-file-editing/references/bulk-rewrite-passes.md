# Bulk Rewrite Passes Across Many Files

For a rename or a repoint that touches dozens of files, one scripted pass is
right and a hand-edit per file is not. What makes it safe is the order: mapping
table first, one pattern per substitution, diff review between passes, and a
restore ladder ready before the first write.

## One pattern per substitution

Build a list of `(pattern, replacement)` pairs and run one `re.sub` per pair.
Do NOT combine them into a single alternation with outer named groups:

```python
# wrong - m.group('g0') is the WHOLE alternative, not the inner capture
combined = '|'.join('(?P<g%d>%s)' % (i, p) for i, (p, _) in enumerate(pairs))
verb = m.group('g%d' % i)          # returns e.g. 'build --profile ./old --profile x'

# right - one pass per pattern, inner groups read from that pattern
for pattern, fn in pairs:
    text = re.sub(prefix + pattern, fn, text)
```

The failure is loud only if you look: the replacement re-embeds the original
text after the inserted one, so a run of 20 files produces 20 plausible-looking
lines that are wrong. Print the diff after every pass and read it before the
next one.

## Consume the command prefix, keep the environment

A replacement that fires on a path token has to decide between a command form
and a prose form from the text immediately before it:

```python
PREFIX = r'(?:(?P<lead>(?:[A-Za-z_][A-Za-z0-9_]*=\S+[ \t]+)*)(?:sh|bash|\./)[ \t]+)?'
```

- prefix matched -> emit the full path (`Element/Maintain/Target/release/Maintain <verb>`)
- otherwise -> emit the short form (`Maintain <verb>`)
- the `lead` group carries `ENV=value ` assignments and must survive the swap;
  dropping them silently changes what the command does.

## Pre-passes for the shapes a token swap mangles

Run these before the token pass, not after:

1. markdown links whose TEXT is the old token - ``[`old/path.sh`](https://...)``
   - collapse the whole link to the replacement; a token swap rewrites the URL
   too and leaves a link to a 404.
2. bare URLs to the old path - replace the URL with the owning repository URL.
3. trailing `# comment` alignment in code blocks - realign AFTER the content
   changes, and recompute the comment text. Slicing the neighbour's line
   (`cmd.ljust(col) + other_line[col:]`) re-emits the neighbour's comment on
   both rows; write the literal comment instead.

## Review, then restore, when the pass is wrong

- `git diff --numstat` after each pass: a count far above the number of
  intended edits means the pass rewrote more than it matched.
- Restore ladder when the card forbids `git checkout|restore|reset`: write
  `git show HEAD:<path>` bytes over the file. Before doing it, confirm the
  working-tree diff for that file is entirely your own lines - restoring over a
  pre-existing modification discards someone's work silently.
- After restoring, re-run the corrected pass and re-read the diff. Do not try to
  invert the bad transformation in place; the original text is in HEAD and the
  inverse regex is another chance to be wrong.

## Never re-pad whole markdown tables

A normaliser that re-lays every table block to its widest cell turns a
three-cell edit into hundreds of alignment-only lines and buries the real
change. Change the cell text in place and leave the pipes ragged - the
formatter owns padding. If the card forbids running the formatter, say the
padding is left to it rather than manufacturing a huge cosmetic diff.

## Monorepos of submodule repositories

When the tree's subdirectories are their own git repos:

- `git status`/`git diff` in the outer repo show NOTHING for a file inside a
  submodule - a clean outer status does not mean the edit landed or vanished.
- `git show HEAD:<submodule-relative path>` run from the outer repo returns
  EMPTY, silently; the restore ladder then writes an empty file.
- Resolve each path to the repo that tracks it (`git -C <dir> ls-files --error-unmatch <path>`)
  and run status, diff and restore there. Verify per repo at the end.

## When HEAD moves under you

If `git show HEAD:<file>` already contains an edit you have not committed, an
external sweep (the workspace auto-committer) committed mid-pass. Check
`git log -1 --format='%h %ad %s'` before concluding the restore failed - and
remember that restoring from that HEAD restores your own intermediate state, so
the sweep's commit is the new baseline. Report the sweep in the handoff; never
imply you ran git yourself.

## Verification sweep

After the last pass, one scan answers "is it done" without reading the diff:

- the negative pattern the card gates on (`rg -n '<gate>' <root>` exits 1)
- the broader pattern the gate misses (`rg -n '<family>/' <root>`) and a manual
  look at every hit - legitimate survivors (kept data files, crate paths,
  repository URLs) look identical to misses at a glance
- every JSON you touched still parses
- line length and tabs on the lines you wrote, if the house style pins them
