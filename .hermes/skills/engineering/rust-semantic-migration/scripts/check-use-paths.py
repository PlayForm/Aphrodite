#!/usr/bin/env python3
"""Resolve every `use crate::...` path in a Rust source root against the module
graph, without invoking cargo.

Usage:
    python3 check-use-paths.py <crate-source-dir> [<subdir> ...]

Exit 0 when every path resolves, exit 1 listing what did not. Use it in a
migration wave whose cargo gate is deferred, and before that gate runs at all:
a bulk relocation mostly breaks imports, and this finds them without a build.

Reported classes:
    FAIL    the path names neither a module nor an item of its parent module
    INLINE  the last segment is an inline namespace (`pub mod X { ... }` with no
            X.rs); expected for ARRT namespace blocks, not a failure
    E0583   a `mod X;` declaration whose file is missing

The scanner is line-oriented and approximates brace depth from raw text, so a
brace inside a string can misplace an inline-module parent. It is a reference
sweep, not a resolver: the compiler still decides. Print `rc=$?` beside it and
read 1 as clean.
"""

import os
import re
import sys

ITEM = re.compile(
    r"^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?"
    r"(?:(?:async|unsafe|const|extern[ \t]+\"[^\"]*\")[ \t]+)*"
    r"(fn|struct|enum|trait|type|union|static|const)[ \t]+([A-Za-z_][A-Za-z0-9_]*)",
    re.M,
)
MACRO = re.compile(r"macro_rules![ \t]*([A-Za-z_][A-Za-z0-9_]*)")
INLINE_MOD = re.compile(r"mod[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*\{")
OUT_MOD = re.compile(
    r"^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?mod[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*;", re.M
)
USE = re.compile(r"^\s*use\s+crate::([A-Za-z0-9_:{},\s]+);", re.M)


def inline_modules(text):
    """(enclosing inline stack, name) for every inline `mod Name {` block."""
    found, stack = [], []
    for m in INLINE_MOD.finditer(text):
        depth = text.count("{", 0, m.start()) - text.count("}", 0, m.start())
        while stack and stack[-1][0] >= depth:
            stack.pop()
        found.append(([s[1] for s in stack], m.group(1)))
        stack.append((depth, m.group(1)))
    return found


def flatten(path):
    """Expand one brace group into full paths."""
    m = re.search(r"\{([^{}]*)\}", path)
    if not m:
        return [path]
    pre, post = path[: m.start()], path[m.end():]
    out = []
    for part in m.group(1).split(","):
        part = part.strip()
        if part:
            out += flatten(pre + part + post)
    return out


def build(root):
    modules, items, inline_names, decls = {}, {}, set(), []
    for dirpath, _, filenames in os.walk(root):
        for fn in sorted(filenames):
            if not fn.endswith(".rs"):
                continue
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, root).split(os.sep)
            stem = rel[-1][:-3]
            base = rel[:-1] if stem == "mod" else rel[:-1] + [stem]
            with open(full, encoding="utf-8", errors="replace") as fh:
                text = fh.read()
            modules[tuple(base)] = full
            items[full] = {m.group(2) for m in ITEM.finditer(text)} | set(MACRO.findall(text))
            for parent, name in inline_modules(text):
                modules[tuple(base) + tuple(parent) + (name,)] = full
                inline_names.add(name)
            for m in OUT_MOD.finditer(text):
                decls.append((full, tuple(base) + (m.group(1),)))
    return modules, items, inline_names, decls


def uses_in(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        lines = fh.read().split("\n")
    i = 0
    while i < len(lines):
        buf, j = lines[i], i
        while buf.count("{") > buf.count("}") and j + 1 < len(lines):
            j += 1
            buf += " " + lines[j].strip()
        m = USE.match(buf)
        if m:
            yield i + 1, m.group(1)
            i = j
        i += 1


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    root = argv[0]
    modules, items, inline_names, decls = build(root)

    scan = [os.path.join(root, d) for d in argv[1:]] or [root]
    files = []
    for base in scan:
        for dirpath, _, filenames in os.walk(base):
            files += [os.path.join(dirpath, f) for f in filenames if f.endswith(".rs")]

    fail, inline, checked = [], [], 0
    for f in sorted(files):
        for lineno, body in uses_in(f):
            for raw in flatten(body):
                raw = re.sub(r"\s+as\s+.*$", "", raw.strip())
                segs = tuple(s.strip() for s in raw.split("::") if s.strip())
                if segs and segs[-1] == "self":
                    segs = segs[:-1]
                if not segs or segs == ("self",):
                    continue
                checked += 1
                if segs in modules:
                    continue
                owner = modules.get(segs[:-1])
                if owner and segs[-1] in items.get(owner, ()):
                    continue
                if segs[-1] in inline_names:
                    inline.append((f, lineno, "::".join(segs)))
                    continue
                fail.append((f, lineno, "::".join(segs)))

    missing = [(f, "::".join(p)) for f, p in decls if p not in modules]

    for f, lineno, p in fail:
        print("FAIL  %s:%d  crate::%s" % (os.path.relpath(f, root), lineno, p))
    for f, lineno, p in inline:
        print("INLINE %s:%d  crate::%s" % (os.path.relpath(f, root), lineno, p))
    for f, p in missing:
        print("E0583 %s  mod %s;" % (os.path.relpath(f, root), p.split("::")[-1]))
    print(
        "checked=%d fail=%d inline=%d e0583=%d" % (checked, len(fail), len(inline), len(missing))
    )
    return 1 if (fail or missing) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
