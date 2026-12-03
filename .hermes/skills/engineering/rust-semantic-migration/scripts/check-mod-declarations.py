#!/usr/bin/env python3
"""Resolve every out-of-line `mod X;` against the logical module directory.

`check-use-paths.py` answers "does this `use crate::` path resolve" and reports
E0583 only as advisory noise: it keys the crate root as a module, and it does
not carry inline `mod Y { ... }` ancestors, so a declaration inside an ARRT
namespace block looks missing when the file is right there. This answers the one
question that noise leaves open, exactly.

    python3 check-mod-declarations.py crates/aphrodite/Source
    python3 check-mod-declarations.py crates/aphrodite/Source Context/Template

Exit 0 = every declared module has a file. Exit 1 = a genuine E0583 (neither
`X.rs` nor `X/mod.rs`) or E0761 (both present).

Limitations, stated so they are not mistaken for passes: `#[cfg(...)]` is not
evaluated (a feature-disabled module is still resolved), and a `#[path = "..."]`
attribute is honoured only on the line immediately preceding the declaration.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

MOD_OUT = re.compile(r"^(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*;")
MOD_IN = re.compile(r"^(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*\{")
PATH_ATTR = re.compile(r'^#\[path\s*=\s*"([^"]+)"\s*\]')

# This repo's crate roots. A root resolves its children against its OWN
# directory, not against `<stem>/`. Extend when a target is added.
ROOT_STEMS = {"Library", "Main", "SetupHelper"}


def code_only(line: str) -> str:
    """Drop a trailing `//` comment and blank out string/char literals."""
    out: list[str] = []
    i, n = 0, len(line)
    while i < n:
        c = line[i]
        if c == "/" and i + 1 < n and line[i + 1] == "/":
            break
        if c == '"':
            i += 1
            while i < n:
                if line[i] == "\\":
                    i += 2
                    continue
                if line[i] == '"':
                    i += 1
                    break
                i += 1
            out.append('""')
            continue
        if c == "'":
            j = i + 1
            if j < n and line[j] == "\\":
                j += 2
            else:
                j += 1
            if j < n and line[j] == "'":  # char literal
                out.append("''")
                i = j + 1
                continue
            out.append(c)  # lifetime
            i += 1
            continue
        out.append(c)
        i += 1
    return "".join(out)


def logical_dir(path: Path) -> Path:
    if path.name == "mod.rs" or path.stem in ROOT_STEMS:
        return path.parent
    return path.parent / path.stem


def scan(path: Path, root: Path, problems: list[str]) -> int:
    checked = 0
    depth = 0
    inline: list[tuple[str, int]] = []  # (name, brace depth of its body)
    pending_path: str | None = None

    for lineno, raw in enumerate(path.read_text().splitlines(), 1):
        line = code_only(raw).strip()
        if not line:
            continue
        if line.startswith("#"):
            m = PATH_ATTR.match(line)
            if m:
                pending_path = m.group(1)
            continue

        opened = MOD_IN.match(line)
        if opened:
            pending_path = None
            inline.append((opened.group(1), depth + 1))
            depth += line.count("{") - line.count("}")
            while inline and inline[-1][1] > depth:
                inline.pop()
            continue

        closed = MOD_OUT.match(line)
        if closed:
            name = closed.group(1)
            base = logical_dir(path).joinpath(*[n for n, body in inline if body <= depth])
            checked += 1
            if pending_path is not None:
                declared = pending_path
                pending_path = None
                target_file = (path.parent / declared).resolve()
                if not target_file.exists():
                    problems.append(
                        f"E0583 {path.relative_to(root)}:{lineno}  mod {name}; -> #[path] {declared} missing"
                    )
                continue
            flat = base / f"{name}.rs"
            legacy = base / name / "mod.rs"
            if flat.exists() and legacy.exists():
                problems.append(
                    f"E0761 {path.relative_to(root)}:{lineno}  mod {name}; -> both "
                    f"{flat.relative_to(root)} and {legacy.relative_to(root)}"
                )
            elif not flat.exists() and not legacy.exists():
                problems.append(
                    f"E0583 {path.relative_to(root)}:{lineno}  mod {name}; -> missing {flat.relative_to(root)}"
                )
            continue

        pending_path = None
        depth += line.count("{") - line.count("}")
        while inline and inline[-1][1] > depth:
            inline.pop()

    return checked


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2

    root = Path(sys.argv[1])
    if not root.is_dir():
        print(f"not a directory: {root}", file=sys.stderr)
        return 2

    target = root / sys.argv[2] if len(sys.argv) > 2 else root
    if target.is_file():
        files = [target]
    elif target.is_dir():
        files = sorted(target.rglob("*.rs"))
    else:
        print(f"not found: {target}", file=sys.stderr)
        return 2

    problems: list[str] = []
    checked = 0
    for f in files:
        checked += scan(f, root, problems)

    for p in problems:
        print(p)
    print(f"checked={checked} missing={len(problems)}")
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main())
