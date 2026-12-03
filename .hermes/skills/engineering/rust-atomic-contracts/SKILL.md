---
name: rust-atomic-contracts
description:
    "Use when atomizing or relocating Rust definitions that are pinned by ABI,
    serialized data, trait/macro rules, test identity, packaging, or published
    Rust interfaces."
version: 1.0.0
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: engineering
category_taxonomy: engineering/rust-atomic-contracts
date: 2026-12-03
metadata:
    hermes:
        tags: [engineering, rust, taxonomy, architecture]
        related_skills:
            [
                rust-module-resolution,
                rust-semantic-migration,
                aphrodite-testing-discipline,
                aphrodite-ccr-protocol,
            ]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
    branches:
        - Development
owns:
    - Exception and contract ledger for nameless exports and atomicity
    - Semantic stability across module migrations
depends_on:
    - rust-source-taxonomy
    - aphrodite-boundaries
supersedes: []
verification:
    source_of_truth:
        - .hermes/skills/engineering/rust-source-taxonomy/SKILL.md
        - crates/aphrodite/Source/Library.rs
        - crates/aphrodite-hermes/Source/Library.rs
mutation_level: read-only
---

# Atomic Definitions and External Contracts

An atomic source address is an internal representation. Its external contract is
not an internal naming choice. This skill identifies when the schema yields to a
pinned name or indivisible language construct.

## Name exceptions

| Boundary         | Preserve                                                                                        |
| ---------------- | ----------------------------------------------------------------------------------------------- |
| C ABI            | extern ABI, no_mangle/export_name, symbol names, signature, ownership and free function         |
| Cargo targets    | Package names, crate types, explicit Library.rs/Main.rs/helper root paths                       |
| Serde            | Exact keys, tags, renames, defaults, enum variants and wire shape                               |
| Tool schema      | Registered names, descriptions, parameter JSON, required fields and output                      |
| Traits           | Trait method, associated type/const names and complete impl                                     |
| Inherent methods | Receiver and meaningful distinct method names                                                   |
| Macros           | Macro namespace, export rules, proc-macro/attribute-macro pinned identifiers                    |
| Tests            | Discovery attributes, test name identity, fixtures, feature gates and counts                    |
| Public Rust      | Published fully-qualified paths and visibility unless an API migration is separately authorized |
| Data assets      | Include paths and embedded directive identifiers, exact bytes where contractual                 |

Preserve the ABI symbol instead of renaming it Fn. A trait implementation is one
atomic definition even when Rust requires multiple methods. A struct's fields
and an enum's variants are not independent source records. An inherent method
can be split into a separate impl block if the original receiver, visibility,
private field access and coherence remain valid.

The no-alias rule is a default for new internal paths. Public compatibility is a
separate contract decision: do not remove an existing published alias or create
an unauthorized breaking change just to achieve a clean tree. A necessary
exception must have an owner, evidence, scope, review decision and removal
condition; no unbounded exception.

## Before moving

Collect the exact published export/ABI list, C header and generated binding
surface; public Rust consumers including binary roots and sibling crates; serde
sample payloads, marker and tool fixtures; test discovery and macro attributes;
embedded resource locations and package contents. Record baseline commit and
feature target. Inspect Maintain/check_ffi_contract.py, cbindgen config,
crates/aphrodite/tests/packaging.rs and bridge codegen at that commit. Do not
assume those paths or arguments never change.

For a new exception, record the actual rule that pins the name, e.g. a
registration macro derives the public name from the function identifier. A
stylistic preference, a grep hit or old directory convention is not a contract.
Use a local import alias only to make a consuming file unambiguous; it does not
create an alternate public address.

## After moving

Compare ABI symbols, headers, generated bindings, package contents, wire and
tool fixtures, test name/count mapping and external Rust paths. Run the
supported target/feature matrix and actual plugin loader round-trip. No
hand-rolled ctypes probe substitutes for the plugin. Preserve exact original
bytes in CCR compression/retrieval, visible preview text, lazy decision priority
and lock lifetimes. No behavior changes in a source-layout wave.

Report missing or unrun gates separately. If a public API move is necessary,
obtain the separate compatibility decision and follow release policy rather than
hiding the break behind the architecture refactor.

## Local claim-to-test matrix

| Claim                  | Evidence source                   | Test                                               | Pass condition                   | Failure response             |
| ---------------------- | --------------------------------- | -------------------------------------------------- | -------------------------------- | ---------------------------- |
| ABI stable             | Symbol and binding baseline       | FFI contract checker and generated binding diff    | Same symbols/signatures          | Restore ABI                  |
| Wire stable            | Serde/tool/CCR fixtures           | Compare serialized and model-visible output        | Same contract                    | Restore spelling or behavior |
| Atomicity legal        | Rust traits and macro definitions | Compiler across targets                            | No coherence or scope failure    | Restore indivisible item     |
| Test and assets stable | Discovery and package inventory   | Compare normalized test set and packaged resources | No loss                          | Restore declaration or path  |
| Public API addressed   | Consumer and release baseline     | Review resolved public paths                       | Unchanged or explicitly approved | Block migration              |
