#!/usr/bin/env python3
"""Find Rust module files that nothing declares.

A file whose parent never writes `mod <stem>;` is not an error anywhere: it is
simply not part of the module graph, so it is never compiled and every resolver
that validates *declarations* reports a clean tree. This finds them by walking
up from each file and looking for a declaration in any `.rs` file of the same or
an ancestor directory inside the given root.

    python3 check-orphan-modules.py crates/aphrodite/Source

Pass a crate's Source root (Library.rs / Main.rs live there), or a subtree when
that is all you changed. Exit 0 when every file is reachable, 1 when any file is
orphaned, 2 on bad usage.
"""

import pathlib
import re
import sys

DECL = re.compile(
    r"^\s*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*[;{]", re.M
)
CRATE_ROOTS = {"Library.rs", "Main.rs", "SetupHelper.rs"}


def declarations(path, cache):
    if path not in cache:
        try:
            cache[path] = set(DECL.findall(path.read_text()))
        except OSError:
            cache[path] = set()
    return cache[path]


def main(argv):
    if len(argv) != 1:
        print("usage: check-orphan-modules.py <dir>", file=sys.stderr)
        return 2
    root = pathlib.Path(argv[0]).resolve()
    if not root.is_dir():
        print(f"not a directory: {root}", file=sys.stderr)
        return 2

    cache = {}
    checked = 0
    legacy = 0
    orphans = []

    for f in sorted(root.rglob("*.rs")):
        if f.name == "mod.rs":
            # Legacy facade. It IS an owner, never a declared child.
            legacy += 1
            continue
        if f.name in CRATE_ROOTS and f.parent == root:
            continue

        checked += 1
        stem = f.stem
        reachable = False
        for d in [f.parent, *f.parent.parents]:
            if root not in d.parents and d != root:
                break
            # Module `d` is declared by `d.rs` beside `d/` or by `d/mod.rs` - not
            # by any `.rs` file that happens to live in `d/`. Scanning the whole
            # directory lets a same-named child in a sibling subtree mask a real
            # orphan (measured: `Unwrap/Read.rs` was hidden by
            # `Unwrap/Matcher/Read.rs`).
            candidates = [d.with_suffix(".rs"), d / "mod.rs"]
            if d == root:
                candidates += [root / name for name in CRATE_ROOTS]
            if any(p.exists() and stem in declarations(p, cache) for p in candidates):
                reachable = True
                break
        if not reachable:
            orphans.append(f)

    for f in orphans:
        print(f"ORPHAN {f.relative_to(root)}  (no `mod {f.stem};` in any ancestor module file)")
    print(f"checked={checked} orphans={len(orphans)} legacy_mod_rs={legacy}")
    return 0 if not orphans else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
