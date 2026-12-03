#!/usr/bin/env python3
"""Restore typographic punctuation a file writer normalised to ASCII.

Usage:
    restore-normalised-punctuation.py <git-rev> <path> [<path> ...]

For each path, compares the working tree with ``<git-rev>:<path>``. A working
line that equals a parent line after normalising the parent (em/en dash to
``-``, ellipsis to ``...``) is restored verbatim from the parent. Only
punctuation-only differences are touched; real edits stay.

Run it after the LAST edit and before staging, so the reviewed diff is the
committed diff. Exit status is 0 even when nothing changed (it is a repair,
not a gate).
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path


def norm(line: str) -> str:
    return line.replace("\u2014", "-").replace("\u2013", "-").replace("\u2026", "...")


def restore(rev: str, path: str) -> int:
    try:
        parent = subprocess.run(
            ["git", "show", f"{rev}:{path}"], capture_output=True, text=True, check=True
        ).stdout.splitlines(keepends=True)
    except subprocess.CalledProcessError:
        print(f"{path}: not in {rev}", file=sys.stderr)
        return -1

    target = Path(path)
    current = target.read_text(encoding="utf-8").splitlines(keepends=True)
    by_normalised = {}
    for line in parent:
        by_normalised.setdefault(norm(line), line)

    out = []
    restored = 0
    for line in current:
        original = by_normalised.get(line)
        if original is not None and original != line:
            out.append(original)
            restored += 1
        else:
            out.append(line)

    if restored:
        target.write_text("".join(out), encoding="utf-8")
    print(f"{path}: restored {restored} line(s)")
    return restored


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    rev, paths = argv[1], argv[2:]
    for path in paths:
        restore(rev, path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
