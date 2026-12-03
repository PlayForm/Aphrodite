# Crate-level verification for Rust edits

For ARRT migrations use rust-semantic-migration: assign semantic families,
shared declaration owners and cross-crate call sites explicitly. A worker's file
rename is not verified until the actual target graph and discovery gates pass.

- **A wave's green suite in the PRIMARY crate is not green in the WORKSPACE.**
  `cargo test -p <primary>` does not compile sibling crates and `cargo check`
  does not compile `#[cfg(test)]` code - a Vec-to-VecDeque field change broke a
  `.last()` call in a sibling crate's TEST module, caught only by
  `cargo test -p <sibling>`. A child's 'all consumers compatible' claim is a
  hypothesis until the parent greps the changed symbol's usages across ALL
  crates (`grep -rn '<field>\.' crates/*/Source --include=*.rs`), classifies
  each call against the new type's API (VecDeque has `back()`/`front()`;
  `last()` and `remove(0)` are Vec-only), and runs every consumer crate's test
  target - the publish workflow's test job surfaces a missed sibling
  test-compile after the Build workflow already succeeded.

- **A dependency that 'is already in Cargo.toml' can still be feature-gated -
  core/shared modules must only use UNCONDITIONAL deps.** `optional = true`
  behind a feature means the crate compiles without it when a sibling builds the
  lib with `default-features = false`; a fix using the optional `lru` dep
  compiled under the primary crate's default-feature build but failed E0433
  ('cannot find crate `lru`') at the sibling's compile. Check the manifest line
  for `optional = true`; if gated, move it to an unconditional dependency or
  gate the usage behind the same feature.

- **A shared type referenced by UNGATED modules must not live in a feature-gated
  module.** `#[cfg(feature = "proxy")] pub mod config;` makes `crate::config::X`
  unresolvable (E0603 private module / E0433) when a sibling builds the lib with
  `default-features = false` - even though `cargo check -p <primary>` (default
  features) passes. Foundation types that ungated consumers (state,
  config_loader, hooks, new feature modules) reference belong in an UNGATED
  module (using its actual semantic address), with gated consumers importing it
  directly; the no-feature sibling build is the only detector, so run
  `cargo check -p <sibling>` after any foundation that adds cross-module types.
