# Reproduction

Read-only. Nothing is written to the database or the repo.

```sh
cd /Volumes/CORSAIR/Developer/macOS/Application/PlayForm/Aphrodite
python3 .hermes/notes/tool-call-behaviour/repro/collect.py
```

`collect.py` opens `~/.hermes/state.db` with `mode=ro`, selects the newest
session per card tag (`R0..R4`, `A1..A5`), parses the assistant `tool_calls`
JSON plus `role='tool'` results, and prints the metrics used by `../INDEX.md`.

Useful flags:

```sh
--sessions A4 A5    # subset of cards
--db /path/state.db # another Hermes store
--max-samples 3     # shorter sample lists
```

The three heuristics the conclusions rest on live at the top of `collect.py`:

- `SEG_SPLIT` - what counts as a chain segment (`&&`, `||`, `;`).
- `EXIT_RE` - what counts as exit ceremony (`echo EXIT`, `$?`).
- `SLOW` + `is_verification_shaped()` - what counts as a verification chain.

Change those deliberately; a casual edit changes the study's population.

Snapshot caveat: a running card's session is a lower bound. The 2026-12-03
snapshot was taken with A5 still running.
