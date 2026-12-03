#!/usr/bin/env python3
"""Prove a source move preserved bytes by comparing LINE MULTISETS, not file pairs.

A carded wave moves many files into fewer, so after the move there is no
one-to-one pair left to `cmp`: 46 legacy files can become 26. Compare the
multiset of meaningful lines instead. Every line present before and absent after
must be a rewrite you can name (a `::Fn::Fn` collapse, a dissolved
`pub mod Fn;`, a `use` path, an item rename, a doc line re-addressed). An
unexplained function body or string literal in the `-` list is a lost
definition.

Modes
-----
    # before the move: snapshot the tree you are about to relocate
    python3 line-multiset-diff.py --dump Source/Flow .hermes/tmp/flow-before.txt

    # after the move: diff the snapshot against the new tree
    python3 line-multiset-diff.py .hermes/tmp/flow-before.txt Source/Context/Flow

Snapshot the WORKING TREE, never `git show HEAD:<tree>`: earlier cards of the
same wave may already have edited files inside your scope, and the working tree
is the content you actually moved. When a `-` line is an earlier card's landed
edit rather than your own rewrite, name it as such - it is not a loss, but it is
not yours either.

Blank lines and `//` lines are ignored by default, because doc re-addressing is
a declared rewrite and would drown the signal; pass `--comments` to include them
when the doc bytes are themselves the contract.

Exit status: 0 = identical line multisets, 1 = deltas printed for attribution.
"""

from __future__ import annotations

import argparse
import collections
import os
import sys

HEADER = "//===FILE=== "


def walk(root: str) -> list[tuple[str, str]]:
    """Every `.rs` file under `root`, as (relative path, absolute path), sorted.

    Includes the node file that sits BESIDE `root` (`Source/Directive.rs` next to
    `Source/Directive/`): the file-over-directory shape puts a context root
    outside the directory it owns, so a walk that starts at the directory misses
    it and the candidate set is short by exactly the root file. That reads as a
    large `gone` against a small `added` - a lost definition - when the file is
    simply not being counted.
    """
    found: list[tuple[str, str]] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames.sort()
        for name in sorted(filenames):
            if name.endswith(".rs"):
                path = os.path.join(dirpath, name)
                found.append((os.path.relpath(path, root), path))
    node = root.rstrip(os.sep) + ".rs"
    if os.path.isfile(node):
        found.append((os.path.basename(root.rstrip(os.sep)) + ".rs", node))
    return found


def dump(root: str, out_path: str) -> int:
    files = walk(root)
    with open(out_path, "w", encoding="utf-8") as out:
        for rel, path in files:
            with open(path, encoding="utf-8") as src:
                body = src.read()
            out.write(f"{HEADER}{rel}\n")
            out.write(body)
            if not body.endswith("\n"):
                out.write("\n")
    return len(files)


def from_dump(path: str) -> dict[str, str]:
    files: dict[str, str] = {}
    rel: str | None = None
    buf: list[str] = []
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            if line.startswith(HEADER):
                if rel is not None:
                    files[rel] = "".join(buf)
                rel = line[len(HEADER) :].strip()
                buf = []
            elif rel is not None:
                buf.append(line)
    if rel is not None:
        files[rel] = "".join(buf)
    return files


def from_tree(root: str) -> dict[str, str]:
    files: dict[str, str] = {}
    for rel, path in walk(root):
        with open(path, encoding="utf-8") as src:
            files[rel] = src.read()
    return files


def meaningful(files: dict[str, str], keep_comments: bool) -> collections.Counter:
    counter: collections.Counter = collections.Counter()
    for body in files.values():
        for line in body.split("\n"):
            stripped = line.strip()
            if not stripped:
                continue
            if not keep_comments and stripped.startswith("//"):
                continue
            counter[stripped] += 1
    return counter


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Compare source trees by line multiset.")
    parser.add_argument("baseline", nargs="?", help="snapshot written by --dump")
    parser.add_argument("new_root", nargs="?", help="new tree to compare against the snapshot")
    parser.add_argument(
        "--dump",
        nargs=2,
        metavar=("ROOT", "OUT"),
        help="write a snapshot of ROOT to OUT and exit",
    )
    parser.add_argument(
        "--comments",
        action="store_true",
        help="include // comment and /// doc lines (default: ignore them)",
    )
    args = parser.parse_args(argv)

    if args.dump:
        count = dump(args.dump[0], args.dump[1])
        print(f"dumped {count} files to {args.dump[1]}")
        return 0

    if not args.baseline or not args.new_root:
        parser.error("give BASELINE and NEW_ROOT, or use --dump ROOT OUT")

    before = meaningful(from_dump(args.baseline), args.comments)
    after = meaningful(from_tree(args.new_root), args.comments)

    gone = before - after
    added = after - before

    for line, count in sorted(gone.items()):
        print(f"- {count}x {line}")
    for line, count in sorted(added.items()):
        print(f"+ {count}x {line}")

    print(f"gone={len(gone)} added={len(added)} identical={before == after}")
    return 0 if before == after else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
