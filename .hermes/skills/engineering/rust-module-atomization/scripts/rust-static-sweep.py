#! /usr/bin/env python3
"""Static sweep for a Rust tree whose card forbids build/check/test/fmt.

Answers the structural questions a build would answer, without touching the
build:

  * does every `pub mod Y;` resolve to a file?
  * is a module or fn name declared twice in one file?
  * does a line exceed the column limit (the tree-wide banner excepted)?
  * is a forbidden token present, or a mandated exact phrase missing?
  * do braces, parens and brackets balance?

Usage:
    python3 rust-static-sweep.py Source
    python3 rust-static-sweep.py Source --max 80 --banner '//==='
    python3 rust-static-sweep.py Source --forbid TODO --forbid 'pub use'
    python3 rust-static-sweep.py Source --require 'Placeholder' \\
        --require 'this wraps cargo'

Exit 0 when clean, 1 when anything is reported. Nothing here compiles code,
so a clean run is a floor, not a green build - say so in the handoff.
"""

import argparse
import re
import sys
from collections import Counter
from pathlib import Path

MOD = re.compile(r"^pub mod ([A-Za-z0-9_]+);", re.MULTILINE)
FN = re.compile(r"^\s*(?:pub(?:\s*\([^)]*\))?\s+)?(?:async\s+)?fn ([A-Za-z0-9_]+)")
CARD_ID = re.compile(r"\bt_[0-9a-f]{8}\b")


def modules(path):
    return MOD.findall(path.read_text(encoding="utf-8", errors="replace"))


def resolve(path, name):
    """Children of D/X.rs live in D/X/ when that folder exists, else in D/."""
    family = path.parent / path.stem
    base = family if family.is_dir() else path.parent
    return [base / (name + ".rs"), base / name / "mod.rs"]


def strip_noise(text):
    text = re.sub(r"//.*", "", text)
    text = re.sub(r'"(?:[^"\\]|\\.)*"', '""', text)
    return re.sub(r"'(?:[^'\\]|\\.)'", "''", text)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root")
    parser.add_argument("--max", type=int, default=80)
    parser.add_argument("--banner", default="//===")
    parser.add_argument("--forbid", action="append", default=[])
    parser.add_argument("--require", action="append", default=[])
    args = parser.parse_args()

    root = Path(args.root)
    if not root.is_dir():
        print("not a directory: %s" % root)
        return 2

    files = sorted(root.rglob("*.rs"))
    problems = []

    for path in files:
        rel = path.relative_to(root)
        names = modules(path)

        for name, count in Counter(names).items():
            if count > 1:
                problems.append("dup-mod %s :: %s x%d" % (rel, name, count))

        for name in names:
            if not any(c.is_file() for c in resolve(path, name)):
                problems.append("unresolved-mod %s :: %s" % (rel, name))

        text = path.read_text(encoding="utf-8", errors="replace")

        for name, count in Counter(FN.findall(text)).items():
            if count > 1:
                problems.append("dup-fn %s :: %s x%d" % (rel, name, count))

        for number, line in enumerate(text.splitlines(), 1):
            if len(line) > args.max and not line.startswith(args.banner):
                problems.append("long %s:%d :: %d cols" % (rel, number, len(line)))

        for token in args.forbid:
            if token in text:
                problems.append("forbidden %s :: %s" % (rel, token))

        if CARD_ID.search(text):
            problems.append("forbidden %s :: card id" % rel)

        clean = strip_noise(text)
        for opened, closed in (("{", "}"), ("(", ")"), ("[", "]")):
            if clean.count(opened) != clean.count(closed):
                problems.append(
                    "balance %s :: %s %d vs %s %d"
                    % (rel, opened, clean.count(opened), closed, clean.count(closed))
                )

    corpus = "\n".join(
        p.read_text(encoding="utf-8", errors="replace") for p in files
    )
    for phrase in args.require:
        if phrase not in corpus:
            problems.append("missing-phrase :: %s" % phrase)

    for each in problems:
        print(each)

    print("%d files, %d problem(s)" % (len(files), len(problems)))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
