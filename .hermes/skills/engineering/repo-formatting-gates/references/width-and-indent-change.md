# Changing a repo's line width or indentation

Answers: where the width and indent style are actually declared, what must move
together, what "tabs everywhere" cannot mean, and how to run and verify a
whole-tree reformat.

## Width is declared once per formatter, never once per repo

| Declaration                                      | Owns                                 |
| ------------------------------------------------ | ------------------------------------ |
| `rustfmt.toml` → `max_width`                     | Rust (`hard_tabs`, `tab_spaces = 4`) |
| `prettier.config.mjs` → `printWidth`             | Markdown, JSON, YAML, TOML, shell    |
| `.editorconfig` → `indent_style` / `indent_size` | editors, not the formatters          |

A change to one of these is a partial change. Rustfmt at 80 with prettier at 100
leaves Markdown tables and shell scripts wrapping at 100 while Rust wraps at 80,
and every later edit re-diffs against whichever formatter ran last. Change every
owner in one commit, and update the comment above the value when it quotes the
old number.

`.editorconfig` does not set a width; do not add `max_line_length` there for
Rust or Markdown - long unbreakable tokens (import paths, links, tables)
legitimately exceed the formatter width, and an editor ruler that flags them is
noise. The formatters are the authority.

## Audit the sibling width keys in the same file

Rustfmt carries per-construct widths beside `max_width`: `array_width`,
`attr_fn_like_width`, `chain_width`, `comment_width`, `fn_call_width`,
`single_line_if_else_max_width`, `struct_lit_width`, `struct_variant_width`.
With `use_small_heuristics` those are derived from `max_width` **only when
unset**; an explicit value wins. A config with `max_width = 120` and every
sub-width at 80 never uses the extra 40 columns - set `max_width` and confirm
every explicit width is `<= max_width`, or the umbrella number is decorative.

`use_small_heuristics = "Max"` is the setting that swallows the change
outright: it lays every construct out at the maximum rather than at the
configured width, so lowering `max_width` from 120 to 80 can leave the file
looking unchanged. When the new width is meant to bind, set it to `"Default"`
and re-read the sub-width keys afterwards - and say in the handoff that the
heuristics changed, because the diff will be much larger than the width number
suggests.

Prettier's equivalents are `tabWidth` (column width of one tab) and
`printWidth`; changing `printWidth` without `tabWidth` changes how many tabs a
line may hold, which is usually intended, but say so.

## "Tabs everywhere" stops at the grammars that reject tabs

YAML and TOML forbid tab indentation; JSON has no indentation grammar but is
conventionally two spaces. Keep the prettier overrides - `*.{yml,yaml}` and
`*.json` → `useTabs: false, tabWidth: 2`, `*.toml` → `parser: "toml"` plus the
same two - and mirror them in `.editorconfig`. Tabs stay the default for
everything the grammar permits (Markdown, shell, Rust through rustfmt's
`hard_tabs`). When asked for "tabs everywhere", state the exception rather than
removing the override: a tab-indented YAML file fails the parser outright
(`Tabs are not allowed as indentation`).

Keep the `[*.rs]` block in `.editorconfig` unsetting indent keys - rustfmt owns
Rust indentation, and an editor setting that competes with it produces saves the
gate immediately rejects.

## A width change is a whole-tree reformat - write pass, then gates

1. Change every config owner (above).
2. Run the repo's own write pass with the trailing check skipped:
   `FORMAT_SKIP_CHECK=1 bash Maintain/Format.sh` (line endings → shell →
   prettier → rustfmt). The script's default mode ends by invoking the full
   `Check.sh`; that also runs clippy, tests and `cargo deny`, which are slow and
   say nothing about the width change.
3. Verify with the read-only formatter gates only: `cargo fmt -- --check` and
   `prettier --check .`. A write pass that cannot pass its own check means the
   two are looking at different file sets.
4. Expect a large diff - every wrapped call chain, array and struct literal
   moves. Review by shape, not by file count: grep the reformatted tree for
   lines still wider than the new width and classify them before touching
   anything (next section).

## Lines wider than max_width are expected - two mechanisms, neither a defect

A green `cargo fmt -- --check` does NOT mean "no line exceeds max_width". Two
kinds of line survive a width change, and hand-wrapping either is a mistake:

- **Comments.** `comment_width` only applies when `wrap_comments = true`; with
  the default (`false`) rustfmt never reflows a comment, so doc comments,
  provenance headers (`// @Lineage ...`), tables and diagram blocks keep their
  authored width. That is deliberate - rewrapping them destroys the layout the
  reader depends on.
- **Files rustfmt never visits.** `cargo fmt` formats only files reachable from
  a crate root. Specs pulled in with `include!` (a `verify!`-style macro
  emitting `mod __framework_verification { include!(...) }`) are compiled but
  never formatted, so they keep the authored compressed style whatever
  `max_width` says.

State the claim the gate supports: "`cargo fmt -- --check` and
`prettier --check .` are green", never "every line is <= 80". If one specific
file must be narrow, that is a manual edit in that file's own style, not a
formatter run - and formatting an `include!`d spec by hand rewrites a fixture
nobody reviews against the formatter.

A nightly-only `rustfmt.toml` (`unstable_features = true`) must be run through
the repo's declared channel (`rust-toolchain.toml`), never `+nightly` or a
stable `cargo fmt`: stable silently drops the unstable keys and reports a
different tree as formatted.
