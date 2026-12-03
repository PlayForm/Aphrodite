---
name: aphrodite-source-relations
description:
    "Use when classifying Aphrodite Rust definitions into the proposed
    normalized reverse-relational bounded contexts and operation-first
    content/tool families; consult before relocating source across old domains."
version: 1.0.0
author: Hermes Agent
license: MIT
platforms: [macos, linux, windows]
category: aphrodite
category_taxonomy: aphrodite/aphrodite-source-relations
date: 2026-12-03
metadata:
    hermes:
        tags: [aphrodite, rust, taxonomy, architecture]
        related_skills:
            [
                rust-module-resolution,
                rust-semantic-migration,
                rust-source-schema-audit,
                aphrodite-development,
                aphrodite-ccr-protocol,
                aphrodite-hook-contracts,
            ]
status: active
scope:
    repositories:
        - PlayForm/Aphrodite
    branches:
        - Development
owns:
    - Aphrodite-specific semantic ownership map and proposed path examples
    - Core versus Hermes interface boundaries and legacy domain classification
depends_on:
    - aphrodite-orientation
    - rust-source-taxonomy
supersedes: []
verification:
    source_of_truth:
        - .hermes/skills/engineering/rust-source-taxonomy/SKILL.md
        - crates/aphrodite/Source/Library.rs
        - crates/aphrodite-hermes/Source/Library.rs
mutation_level: read-only
---

# Aphrodite Source Relations

This skill applies the canonical rust-source-taxonomy to Aphrodite. It is a
target design, not a claim that Development has already been migrated. The
source tree at the working commit, Cargo manifests and actual consumers are the
authority for current paths. Read definitions before assigning ownership.

## Bounded contexts (core crate)

| Target        | Existing candidates                                | Meaning                                                                   |
| ------------- | -------------------------------------------------- | ------------------------------------------------------------------------- |
| ABI           | ABI                                                | Stable exported C interface, handles and boundaries                       |
| Configuration | Configuration, ConfigurationLoader, Home           | Configuration representation, paths, inputs, defaults, resolution         |
| Content       | Preview, StructExtract, Stage2, ChainSplit         | Content kind, detection, parsing, projection, reduction, extraction       |
| Context       | Flow, Directive, Template, Scripting               | Prompt/context composition, directives and script behavior                |
| Session       | State, Session, Catalog, Marker, Retrieve, Resolve | Session identity, lifecycle, stored content and its projections           |
| Transport     | Proxy, HTTP portions of Boot and Guard             | HTTP request/response, relay, CCR adapters, upstream and transport policy |
| Runtime       | Debug, Logging, Sync, PollWorker, Prefetch         | Observability, scheduling, synchronization, worker lifecycle              |
| Setup         | Setup                                              | Installation, artifacts, platform registration and verification           |

These are candidate ownership contexts, not mechanical directory moves. Hook
responsibilities should be classified by the contract and lifecycle they
observe; retain an explicit adapter boundary if it is independently meaningful.
Home paths split by configuration/runtime ownership - but `Configuration`,
`ConfigurationLoader` and `Home` are one ownership family across THREE feature
boundaries, not one context. `Source/Library.rs` declares `Configuration` under
`#[cfg(feature = "proxy")]` and the other two ungated, because
`aphrodite-hermes` depends on `aphrodite` with `default-features = false` and
calls `aphrodite::ConfigurationLoader::Configuration::...` and
`aphrodite::Home::Runtime::...` from its own ungated modules. Folding the loader
into `Configuration/Load` or Home into `Configuration/Home` therefore deletes
the bridge's config and home access from the no-proxy build, so each keeps its
own top-level ungated context and is ARRT-ified in place. Read the declaration
line in `Library.rs` before applying any row that merges contexts: the gate, not
the semantic argument, decides that row. Guard is not one universal policy:
authentication, ABI validation and content guards differ. Boot contains
binary-owned modules; never move them under the library simply to fit a diagram.
Runtime can own worker scheduling without taking ownership of the session
records or content operations workers access.

## Content families

Operation-first, relation-first, subject-last. Do not build a second
entity-first directory matrix over the same files.

```text
Content/
    Detect/
        Git.rs
        JSON.rs
    Parse/
        Git.rs
        Record/
            Git.rs
    Record/
        Git.rs
    Summary/
        Git.rs
    Render/
        Git.rs
    Preview/
        Git.rs
    Reduce/
        JSON.rs
    Recognize/
        Function/
            Rust.rs
            Python.rs
            Go.rs
            JS.rs
        Class/
            Python.rs
            JS.rs
        Trait/
            Rust.rs
    Split.rs
    Split/
        Close.rs
        Quote.rs
    Segment.rs
    Segment/
        Marker.rs
    Marked/
        Command.rs
        Output.rs
    Prepared.rs
    Prepared/
        Apply.rs
        Claims.rs
        Prepare.rs
        Segment.rs
    Hint/
        Error.rs
        Signal.rs
        Truncate.rs
```

Git status preview builder is a composition of parser and renderer in the
existing source, not a duplicate implementation. Retain the distinct atomic
entry point. A parsed Git status record, a Git log record and a summary are
distinct types; differentiate subjects or relations when their meanings collide.
Shared content input and type classification stay in the smallest shared,
feature-safe owner. Preserve lazy priority and exact model-visible preview
strings. Stage2 reduction is not the same operation as Preview. Compression and
retrieval must preserve exact original bytes and marker contracts; grouping does
not authorize behavior changes.

Chain splitting is one machine inside this context, not a top-level domain:
`Split.rs` plus `Split/{Close,Quote}.rs` parse a command; `Marked/` writes the
marker rewrite and re-reads the marked output back apart; `Segment.rs` plus
`Segment/Marker.rs` is the item passed between them and the exact bytes of its
wire marker; `Prepared/` owns the batch a split produces, where prepare is pure
and apply is the only mutating leaf; `Hint/` is the per-segment error hint. The
marker geometry is part of the CCR contract - a relocation may not change a
produced byte, and the hint vocabulary is content-level only, never mechanism
vocabulary.

## Session and transport

Stored session state is a model of its relations, not a generic State dumping
ground. Session/Store.rs may own the atomic Struct with related operation files,
but transposition must respect inherent method ownership, privacy and all
cross-crate consumers. The marker collection is not an exception:
`Session/Entry/Marker.rs` is a unary relation directory (its stem duplicates the
wire-format sibling `Session/Marker.rs`) and is never a valid target. The landed
form nests the stored ring under the catalog it belongs to:
`Session/Catalog/Marker.rs` (the bounded collection) beside
`Session/Catalog/Marker/{Entry,Record,Cap}.rs`, while the wire-format grammar
stays at `Session/Marker.rs` + `Session/Marker/Format.rs`. `Session/Catalog.rs`
is the catalog's summary (`Fn`), so the ring is its subordinate value - the
`Build.rs`/`Build/Stamp.rs` shape. Do not invent a persistent database: the
current inline store and transport/backend storage differ in lifetime and
contract.

A transport CCR create request, command, decode result, execution outcome,
rejection and notification event are distinct definitions. Suggested
classification families include Transport/Request/Create.rs,
Transport/Decode/Create.rs, Transport/Command/Create.rs and
Transport/Execute/Create.rs, with CCR retained as a meaningful subcontext where
other create operations would collide. The exact plan must be derived from
consumers. Transport handles wire contracts; session/content own core behavior.
Never merge an HTTP handler and a domain mutation merely because both are named
Create.

## Hermes crate

Keep aphrodite-hermes as a separate adapter crate, with its no-default-feature
dependency on aphrodite, generated bindings and loader contracts intact. For
tools, the operation/relation is the query axis:

```text
Tool/
    Register/
        Compress.rs
        Retrieve.rs
    Schema/
        Compress.rs
        Retrieve.rs
    Execute/
        Compress.rs
    Classify/
        Compress.rs
    Unwrap/
        Terminal.rs
        Read.rs
```

The tool registry is the index over registrations, not the owner of all
implementation definitions. Schema definitions belong to the tool schema
relation; aggregate schema enumeration is a separate atomic operation. Do not
force a new Execute file for a tool whose handler is already atomic. A
registration function returns a name/handler; its schema returns JSON; the
compress execution stores original content, records a marker and returns the
contract JSON. These are separate operations and remain separate files. Keep
exact aphrodite_* names, descriptions and parameter JSON (model-visible text and
downstream callers are contracts). Hook events, session watcher, health,
directives and runtime debugging retain real boundaries. Do not merge core and
Hermes implementations based on identical filenames.

## Example semantic mappings

| Legacy path (relative to Source)           | Proposed path                   | Kind |
| ------------------------------------------ | ------------------------------- | ---- |
| Preview/Parse/Git/Fn.rs                    | Content/Parse/Git.rs            | Fn   |
| Preview/Render/Git/Fn.rs                   | Content/Render/Git.rs           | Fn   |
| Preview/Builder/Git.rs                     | Content/Preview/Git.rs          | Fn   |
| StructExtract/Recognize/Rust/Trait/Fn.rs   | Content/Recognize/Trait/Rust.rs | Fn   |
| Stage2/Reduce/JSON/Fn.rs                   | Content/Reduce/JSON.rs          | Fn   |
| Configuration/Path/Classify/Fn.rs (Hermes) | Configuration/Classify/Path.rs  | Fn   |
| Tool/Registry/Compress/Fn.rs (Hermes)      | Tool/Register/Compress.rs       | Fn   |
| Schema/Compress/Fn.rs (Hermes)             | Tool/Schema/Compress.rs         | Fn   |
| Tool/Compress/Fn.rs (Hermes)               | Tool/Execute/Compress.rs        | Fn   |

All rows are proposed mappings, based on the inspected branch at 8bf7bfb. They
are not a complete migration ledger, nor do they authorize source moves. Use
rust-semantic-migration to resolve collisions and privacy, actual target
membership, tests and external consumers.

## Local claim-to-test matrix

| Claim                           | Evidence source                  | Test                         | Pass condition               | Failure response    |
| ------------------------------- | -------------------------------- | ---------------------------- | ---------------------------- | ------------------- |
| Context is meaningful           | Definitions and call graph       | Read owner and consumers     | Same lifecycle and boundary  | Reclassify          |
| Tool relations distinct         | Handler/schema/execution files   | Compare exact tool contract  | One operation per definition | Keep separate       |
| Shared code feature-safe        | Cargo manifests and target graph | No-default and bridge checks | No proxy-only leak           | Retain shared owner |
| Semantic moves preserve product | CCR/hook contracts and fixtures  | Existing real loader tests   | Same observable results      | Block move          |
