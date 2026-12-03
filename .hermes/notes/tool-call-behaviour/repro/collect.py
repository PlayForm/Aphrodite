#!/usr/bin/env python3
"""Reproduce the kanban tool-call study (read-only).

Source of truth: ~/.hermes/state.db (Hermes session/message store).
Nothing is written; the database is opened with mode=ro.

Usage:
    python3 .hermes/notes/tool-call-behaviour/repro/collect.py
    python3 .hermes/notes/tool-call-behaviour/repro/collect.py --sessions A4 A5
    python3 .hermes/notes/tool-call-behaviour/repro/collect.py --db /path/state.db

The study population is the kanban worker sessions whose title starts with a
card id (R0..R4, A1..A5), one session per card (the latest run of that card).
The author's own session ("Make all loading lazy") and the "Kanban progress
check" monitor session are deliberately excluded.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sqlite3
import statistics as st
import sys
from collections import Counter

DEFAULT_TITLES = ["R0", "R1", "R2", "R3", "R4", "A1", "A2", "A3", "A4", "A5"]

# A command is "slow-phase shaped" when every segment is a known build/test
# phase (or a cd/echo prologue). This is the population a backgrounding rule
# should cover; it is deliberately narrower than "starts with cargo".
SLOW = (
    "cargo", "npm", "pnpm", "yarn", "make", "cmake", "docker", "podman",
    "git clone", "git push", "git fetch", "go build", "go test", "pytest",
    "uv ", "npx", "brew", "rustup", "bazel", "gradle", "mvn",
)

EXIT_RE = re.compile(r"echo\s+[\"']?EXIT|\$\?", re.I)
CHAIN_RE = re.compile(r"&&|\|\|")
# A prologue may be separated by &&, ; or a newline: the model also writes
# multi-line scripts (`cd X\nFILES=...`), which are valid shell.
CD_RE = re.compile(r"^cd\s+[^;&|\n]+\s*(?:&&|;|\n)\s*")
SEG_SPLIT = re.compile(r"&&|\|\||;|\n")


def parse_calls(raw: str):
    """Hermes stores OpenAI-shaped tool_calls JSON on the assistant message."""
    try:
        arr = json.loads(raw)
    except Exception:
        return []
    out = []
    for c in arr or []:
        fn = (c or {}).get("function") or {}
        name = fn.get("name") or c.get("name")
        args = fn.get("arguments")
        try:
            args = json.loads(args) if isinstance(args, str) else (args or {})
        except Exception:
            args = {}
        out.append((name, args))
    return out


def segments(command: str):
    return [s.strip() for s in SEG_SPLIT.split(command) if s.strip()]


def body(command: str) -> str:
    m = CD_RE.match(command.strip())
    return command.strip()[m.end():] if m else command.strip()


def is_verification_shaped(command: str) -> bool:
    parts = segments(command)
    return len(parts) >= 2 and all(
        any(p.startswith(prefix) for prefix in SLOW) or p.startswith("cd ") or p.startswith("echo")
        for p in parts
    )


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--db", default=os.path.expanduser("~/.hermes/state.db"))
    ap.add_argument("--sessions", nargs="*", default=DEFAULT_TITLES)
    ap.add_argument("--max-samples", type=int, default=8)
    args = ap.parse_args()

    if not os.path.exists(args.db):
        print(f"missing database: {args.db}", file=sys.stderr)
        return 2

    con = sqlite3.connect(f"file:{args.db}?mode=ro", uri=True)
    cur = con.cursor()

    sessions = {}
    for tag in args.sessions:
        row = cur.execute(
            "select id, title from sessions where title like ? order by started_at desc limit 1",
            (tag + " %",),
        ).fetchone()
        if row:
            sessions[tag] = (row[0], row[1])

    print("== population ==")
    for tag, (sid, title) in sessions.items():
        print(f"  {tag:3} {sid[:16]}  {title[:72]}")
    if not sessions:
        print("no matching sessions", file=sys.stderr)
        return 1

    calls, results, turns = [], [], 0
    per_session = {}
    for tag, (sid, _title) in sessions.items():
        mine = []
        for (raw,) in cur.execute(
            "select tool_calls from messages where session_id=? and tool_calls is not null and tool_calls!='' order by id",
            (sid,),
        ):
            mine += parse_calls(raw)
            turns += 1
        res = list(cur.execute(
            "select tool_name, content from messages where session_id=? and role='tool' order by id",
            (sid,),
        ))
        per_session[tag] = (mine, res)
        calls += mine
        results += res

    # ── tool mix ──
    print("\n== tool mix ==")
    for name, count in Counter(n for n, _ in calls).most_common():
        print(f"  {name:16} {count:5d}")

    # ── terminal behaviour ──
    term = [a for n, a in calls if n == "terminal" and isinstance(a.get("command"), str)]
    cmds = [a["command"] for a in term]

    def pct(x: int, n: int) -> str:
        return f"{x} ({100 * x / n:.0f}%)" if n else "0"

    print("\n== terminal ==")
    print(f"  calls              {len(cmds)}")
    print(f"  turns              {turns}")
    print(f"  calls/turn         {len(calls) / max(turns, 1):.2f}")
    print(f"  starts with 'cd '  {pct(sum(c.strip().startswith('cd ') for c in cmds), len(cmds))}")
    print(f"  contains && or ||  {pct(sum(bool(CHAIN_RE.search(c)) for c in cmds), len(cmds))}")
    print(f"  contains ';'       {pct(sum(';' in c for c in cmds), len(cmds))}")
    print(f"  exit ceremony      {pct(sum(bool(EXIT_RE.search(c)) for c in cmds), len(cmds))}")
    print(f"  workdir argument   {pct(sum('workdir' in a for a in term), len(term))}")
    print(f"  background=true    {pct(sum(a.get('background') is True for a in term), len(term))}")
    print(f"  distinct commands  {len(set(cmds))}")
    if cmds:
        print(f"  avg / max length   {round(st.mean([len(c) for c in cmds]))} / {max(len(c) for c in cmds)}")

    seg_counts = Counter(min(len(segments(c)), 9) for c in cmds)
    print("\n== segments per terminal call (9 = 9+) ==")
    print("  " + "  ".join(f"{k}:{v}" for k, v in sorted(seg_counts.items())))
    print(f"  median             {st.median([len(segments(c)) for c in cmds])}")
    print(f"  <=6 segments       {sum(1 for c in cmds if len(segments(c)) <= 6)} of {len(cmds)}")
    print(f"  multi-line scripts {sum(1 for c in cmds if chr(10) in c.strip())}")

    first = Counter()
    for c in cmds:
        b = body(c)
        tok = re.split(r"[\s;|&({]", b)[0] if b else ""
        first[tok] += 1
    print("\n== first token after a leading cd ==")
    for k, v in first.most_common(14):
        print(f"  {k or '(empty)':12} {v}")

    print("\n== exit codes (terminal results) ==")
    exits = Counter()
    for _name, content in results:
        m = re.search(r'"exit_code":\s*(-?\d+)', content or "")
        if m:
            exits[int(m.group(1))] += 1
    print("  " + "  ".join(f"{k}:{v}" for k, v in exits.most_common(8)))

    # ── command classes ──
    bg = [c for a in term if a.get("background") is True for c in [a.get("command", "")]]
    sleepers = [c for c in cmds if re.search(r"\bsleep\b", c)]
    ver = [c for c in cmds if is_verification_shaped(c)]
    print("\n== classes ==")
    print(f"  background=true    {len(bg)}")
    print(f"  sleep in command   {len(sleepers)}")
    print(f"  verification-shaped chains {len(ver)}")
    for c in ver[: args.max_samples]:
        print(f"    - {c[:150]}")

    # ── execute_code ──
    ec = [a for n, a in calls if n == "execute_code"]
    print("\n== execute_code ==")
    print(f"  calls              {len(ec)}")
    if ec:
        lens = [len(str(a.get("code", ""))) for a in ec]
        print(f"  avg / max code len {round(st.mean(lens))} / {max(lens)}")

    # ── results ──
    sizes = [len(c or "") for _n, c in results]
    print("\n== tool results ==")
    print(f"  count              {len(sizes)}")
    print(f"  total bytes        {sum(sizes)}")
    if sizes:
        print(f"  >256B (compressed) {sum(s > 256 for s in sizes)} ({100 * sum(s > 256 for s in sizes) / len(sizes):.0f}%)")
        print(f"  >4KB               {sum(s > 4096 for s in sizes)}")

    # ── wall clock ──
    print("\n== wall clock ==")
    for tag, (sid, _t) in sessions.items():
        row = cur.execute("select started_at, ended_at from sessions where id=?", (sid,)).fetchone()
        last = cur.execute("select max(timestamp) from messages where session_id=?", (sid,)).fetchone()[0]
        dur = ((row[1] or last or row[0]) - row[0]) / 60
        n = len(per_session[tag][0])
        print(f"  {tag:3} {dur:6.1f} min  calls={n:4d}  calls/min={n / max(dur, 0.1):.2f}")

    # ── samples ──
    print("\n== longest distinct commands ==")
    for c in sorted(set(cmds), key=len)[-args.max_samples:]:
        print(f"  - {c[:200].replace(chr(10), ' ')}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
