# Compression tuning (`aphrodite.toml`)

Setting the compression surface for a stated goal, and the values whose `0` means
the opposite of what the key name suggests. Read this before editing
`~/.hermes/aphrodite/aphrodite.toml`; the shipped template
(`crates/aphrodite/templates/aphrodite.toml`) is the spec and its per-key
annotations are the authority over any installed copy.

## Start from the goal, not the keys

- **"maximum compression"** - every payload above a floor becomes a CCR marker.
- **"always full preview"** - markers must exist and must not be truncated.

The two are coupled: `auto_expand = true` pastes the payload back inline, so no
marker and no preview survives. Never set it true while previews are wanted.

## Values that read backwards

| Key                                             | `0` means                                      | Note                                                                                       |
| ----------------------------------------------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------ |
| `engine_threshold_pct`                          | **never archive** (engine off)                 | not "maximum" - use ~20 for aggressive archiving; gated by `engine_min_msgs`               |
| `tool_threshold_token` / `tool_threshold_cache` | **always compress**                            | below ~256 B a marker (hash + full preview + meta) costs more than the payload it replaces |
| `terminal_threshold`                            | **always compress**                            | same floor as above                                                                        |
| `inline_threshold`                              | **inline store disabled** (everything durable) | a storage location, not a ratio knob                                                       |
| `preview_max_chars`                             | **unlimited = full preview**                   | any non-zero value is a hard cut on the whole rendered string, mid-word included           |
| `auto_expand_limit`                             | auto-expands nothing                           | inert while `auto_expand = false`                                                          |
| `store_max_entries` / `store_max_bytes`         | unlimited                                      | never lower these "for compression": eviction is a retrieval miss                          |
| `code_multiplier`                               | -                                              | `1.0` = code at the base threshold = maximum compression for code                          |

## Maximum-compression + full-preview preset

```toml
[compression]
engine_threshold_pct = 20    # 0 = never archive; 20 is the earliest useful gate
engine_protect_first = 2
engine_protect_last = 5
engine_min_msgs = 8
tool_threshold_token = 256   # the floor where a marker still saves bytes
tool_threshold_cache = 256
terminal_threshold = 256
inline_threshold = 256       # only sub-256 B stays in the in-memory map
auto_expand = false          # required for markers AND previews
code_multiplier = 1.0

[previews]
preview_max_chars = 0        # unlimited
```

Leave `[templates]` **absent**: the hardcoded builders compute values no format
string reaches (file/dir counts, extension histograms, JSON key lists), and a
configured family replaces them for the types it names.

`0` on the three thresholds is the literal "always compress" value - reach for
it only when the goal really is every payload, because each marker also carries
its preview and meta.

## Apply and verify

```sh
curl -s -X POST http://127.0.0.1: < cache_port > /reload
```

The JSON answer splits the file in two, and that split is the verification:

- `compression` - applied **now** (`tool_threshold_*`, `inline_threshold`,
  `code_multiplier`, `auto_expand`);
- `parsed_only` - read by the **dylib** at load (`terminal_threshold`,
  `engine_threshold_pct`, `preview_max_chars`): these change only after the
  gateway restarts.

Write the response to a file and read it - a reload reply is a tool result like
any other and may come back as a marker.

## Pitfalls

- **Do not regenerate the file to tune it.** `aphrodite setup --force` rewrites
  it from the template (backing the old one up to `aphrodite.toml.bak-<epoch>`
  first). Preserving tuning means running `setup` _without_ `--force` and
  reading the audit line: `config kept: ... / matches the shipped spec`, or the
  list of spec keys the file is missing. The audit compares keys, not values.
- **Thresholds low enough to blind the session.** At 256 B nearly every tool
  result becomes a marker, and some markers come back `hash not found in
session store` - the store path drops a share of them. When a marker misses,
  re-run the command that produced it; do not assume the content is recoverable.
  If the noise costs more than it saves, raise the three thresholds to
  1024 or 4096 and `POST /reload`; nothing else needs to change.
- **An installed file's comments are not the spec.** They were generated by
  whatever setup wrote it and can name paths that no longer exist. Compare
  against `crates/aphrodite/templates/aphrodite.toml` before trusting a
  comment.
