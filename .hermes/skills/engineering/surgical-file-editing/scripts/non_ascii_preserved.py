#!/usr/bin/env python3
"""Assert every non-ASCII run in `git show HEAD:<path>` survives in the working copy.

Usage:
    non_ascii_preserved.py <git-dir> <path> [<path> ...]

Paths are relative to <git-dir>. Run it over the whole touched set after the
last patch of a pass on files that carry non-ASCII (em dashes, ellipses, micro
signs, curly quotes).

Why runs and not characters: the write pipeline ASCII-folds a punctuation run
into one or more ASCII characters, so a character count can stay plausible while
the bytes changed. Comparing the multiset of contiguous non-ASCII runs catches a
fold that also splits or merges a run.

Exit: 0 all preserved, 1 any run lost, 2 usage or git error.
"""

import collections
import os
import subprocess
import sys


def runs(text):
    """Every contiguous non-ASCII run, in order."""
    out, buf = [], []
    for ch in text:
        if ord(ch) > 127:
            buf.append(ch)
        elif buf:
            out.append("".join(buf))
            buf = []
    if buf:
        out.append("".join(buf))
    return out


def main(argv):
    if len(argv) < 3:
        print(__doc__.strip().splitlines()[0], file=sys.stderr)
        print("usage: non_ascii_preserved.py <git-dir> <path> [<path> ...]", file=sys.stderr)
        return 2

    repo, paths = argv[1], argv[2:]
    lost_any = False

    for rel in paths:
        try:
            head = subprocess.run(
                ["git", "-C", repo, "show", "HEAD:" + rel],
                capture_output=True,
                text=True,
                check=True,
            ).stdout
        except subprocess.CalledProcessError:
            print(f"{rel}: NOT IN HEAD - nothing to compare (new or renamed file?)")
            continue

        path = os.path.join(repo, rel)
        try:
            with open(path, encoding="utf-8") as fh:
                cur = fh.read()
        except OSError as exc:
            print(f"{rel}: UNREADABLE - {exc}")
            lost_any = True
            continue

        before = collections.Counter(runs(head))
        after = collections.Counter(runs(cur))
        lost = before - after
        gained = after - before

        if lost:
            lost_any = True

        print(f"{rel}: {'FOLDED' if lost else 'PRESERVED'}")
        print(f"  HEAD runs: {dict(before) or '{}'}")
        print(f"  work runs: {dict(after) or '{}'}")
        if lost:
            print(f"  LOST:      {dict(lost)}")
        if gained:
            print(f"  gained:    {dict(gained)}  (text you added - not a failure)")
        print(f"  tabs={cur.count(chr(9))} bytes={len(cur.encode())}")

    return 1 if lost_any else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
