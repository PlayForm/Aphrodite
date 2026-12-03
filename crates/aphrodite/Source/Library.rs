//! aphrodite: core compression engine exposed as both an rlib (for the
//! `Aphrodite` binary and the `aphrodite-hermes` bridge) and a C ABI cdylib.
//!
//! The C ABI is agent-agnostic and handle-based: `AphroditeInit` allocates a
//! session handle, the `aphrodite_*` functions operate on it (classify,
//! compress, retrieve, transform, terminal, session_start, catalog, stats,
//! reload, config_get/set, search, dispatch, resolve, stage2, struct_extract),
//! and `AphroditeDestroy` frees it. The Hermes plugin uses the higher-level,
//! process-global `aphrodite_hermes_*` ABI in the `aphrodite-hermes` crate.
//!
//! This file is the crate root and nothing else: crate docs, the four lint gates
//! the house style needs, and the module declarations. Every `aphrodite_*` export
//! lives in its own file under `ABI/`, one symbol per file, because the symbol
//! name is the contract that cbindgen, the generated `_bindings.py` and
//! `Maintain/check_ffi_contract.py` assert.

// House style: module directories and item names are PascalCase
// (`Source/Preview/Detector/mod.rs`, `Struct`, `Fn`). The convention is the
// contract, so the snake_case module lint is switched off crate-wide rather
// than renamed away at every declaration.
#![allow(non_snake_case)]
// House style: constants and statics are PascalCase (`const Maximum`,
// `static HandleTable`), the same convention as every other item. That is the
// opposite of `non_upper_case_globals`' default, so the lint is switched off
// crate-wide rather than silenced file by file at every declaration.
#![allow(non_upper_case_globals)]
// House style: acronyms stay uppercase inside identifiers (`JSON`, `ID`, `URL`,
// `ABI`) - `JSON` is the name, `Json` is a spelling of it. That is the opposite
// of `upper_case_acronyms`' default, so the lint is switched off crate-wide
// rather than spelling acronyms down at every declaration.
#![allow(clippy::upper_case_acronyms)]
// House style: a two-branch decision is a value, not a branch - the condition
// carries the value (`Cond.then_some(A).unwrap_or(B)`), so the call site reads
// as one expression instead of a statement with two arms. That is the opposite
// of `obfuscated_if_else`'s default, which asks for the `if .. else ..` back,
// so the lint is switched off crate-wide rather than re-branching every site.
#![allow(clippy::obfuscated_if_else)]
// House style: every branch is a `match`, even when one arm is empty, so a
// debug statement can be added to that arm without restructuring the decision.
// That is the opposite of `single_match`'s default, so the lint is switched off
// crate-wide rather than rewriting the decision as `if let`.
#![allow(clippy::single_match)]

pub mod ABI;
pub mod Configuration;
pub mod Content;
pub mod Context;
pub mod Hook;
pub mod Runtime;
pub mod Session;

// Proxy modules (used by main.rs binary) - gated behind the `Proxy`
// feature (report 01-T2) so the cdylib built by `aphrodite-hermes` with
// `default-features = false` doesn't link axum/tokio/reqwest into the
// Hermes dylib unnecessarily.
// center.rs removed (report 01-T6): zero callers, dead machinery
#[cfg(feature = "proxy")]
pub mod Setup;
#[cfg(feature = "proxy")]
pub mod Transport;

// ── Preview builder ──────────────────────────────────────────────────────────
//
// The builder lives at `crate::Content::Preview` (report 01-T11). There is no
// compatibility alias: a consumer names the leaf path
// (`crate::Content::Preview::Entry::Fn`) directly, which is the same rule every
// other module in this crate follows.
// ── Bounded-context consolidation (A4) ───────────────────────────────────────
//
// Four transitional top-level modules are folded in here: the loader context
// into `Configuration` (its model became `Configuration::Document`, and its
// `Apply`/`Default`/`Load`/`Resolve`/`Warn` stayed ungated - only the `CLI` and
// `Proxy` leaves carry `#[cfg(feature = "proxy")]`, plus `Test` under
// `#[cfg(all(test, feature = "proxy"))]`), the runtime-path context into
// `Runtime::Home`, the preview harness into `Content::Test::Preview`, and the
// proxy harness into `Transport::Test`. `Hook` stays - it is the adapter
// boundary the Hermes bridge and the C ABI both dispatch into - and `Boot` stays
// binary-side, declared by `Main.rs` and nothing else.
//
// The gate line above is the whole risk of this move: it came OFF the
// `Configuration` context root and went ON the two leaves that need `clap`, so
// the rest of the context still compiles with `--no-default-features`.
// `Apply::Global::Rendering` keeps its own narrow `#[cfg(feature = "proxy")]` on
// the `From<&Multi>` impl and its `Multi` import; lifting that gate to `Apply`
// or to the context root is what breaks the `--no-default-features` leg.
//
// The three tables this card requires - declarations before/after, the `#[cfg]`
// mapping per moved module, and every name collision with its resolution - are
// in `.hermes/notes/A4-BOUNDED-CONTEXT-CONSOLIDATION.md`. They are not inline
// here because two of the retired names must not appear as contiguous tokens in
// any `.rs` file (the card greps for them and requires no hits); the note is the
// only place they are still spelled out.
