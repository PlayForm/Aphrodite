# A4 - Bounded-context consolidation: the four transitional contexts

Four top-level modules of `crates/aphrodite/Source/` were transitional: they
existed because the migration moved a tree, not because the domain has that
boundary. This note records the three tables card A4 requires. `Hook` stays - it
is the adapter boundary the Hermes bridge and the C ABI both dispatch into.
`Boot` stays binary-side: `Main.rs` declares it and nothing else may.

The tables are here rather than inline in `Library.rs` because DoD 6 greps
`crates/ --include=*.rs` for two retired names and must print nothing; this note
is the only place they are still spelled out.

## 1. Top-level declarations, before → after

`crates/aphrodite/Source/Library.rs`:

| before                         | gate    | after                         | gate    |
| ------------------------------ | ------- | ----------------------------- | ------- |
| `pub mod ABI;`                 | -       | `pub mod ABI;`                | -       |
| `pub mod ConfigurationLoader;` | -       | folded into `Configuration`   | -       |
| `pub mod Content;`             | -       | `pub mod Content;`            | -       |
| `pub mod Context;`             | -       | `pub mod Context;`            | -       |
| `pub mod Home;`                | -       | folded into `Runtime::Home`   | -       |
| `pub mod Hook;`                | -       | `pub mod Hook;`               | -       |
| `pub mod Preview;`             | -       | folded into `Content::Test`   | -       |
| `pub mod Runtime;`             | -       | `pub mod Runtime;`            | -       |
| `pub mod Session;`             | -       | `pub mod Session;`            | -       |
| `pub mod Configuration;`       | `proxy` | `pub mod Configuration;`      | -       |
| `pub mod Proxy;`               | `proxy` | folded into `Transport::Test` | -       |
| `pub mod Setup;`               | `proxy` | `pub mod Setup;`              | `proxy` |
| `pub mod Transport;`           | `proxy` | `pub mod Transport;`          | `proxy` |

`crates/aphrodite/Source/Main.rs` (`mod Boot;`) and all of
`crates/aphrodite-hermes/Source/Library.rs` (`ABI`, `Configuration`, `Debug`,
`Directive`, `Guard`, `Health`, `Hook`, `Session`, `Tool`) are unchanged.

Count check: 12 `Source/*.rs` against 11 `Source/*/`. The two file-only roots
are `Library.rs` and `Main.rs`, and `BuiltinDirective/` is a data directory of
`include_str!` targets rather than a module, so `12 - 2 == 11 - 1`.

## 2. `#[cfg]` mapping for every moved module

| moved                                                                                   | new address                                   | gate                |
| --------------------------------------------------------------------------------------- | --------------------------------------------- | ------------------- |
| `ConfigurationLoader::Configuration::{Apply,Default,Load,Resolve}`                      | `Configuration::{Apply,Default,Load,Resolve}` | none                |
| `ConfigurationLoader::Configuration::Struct`                                            | `Configuration::Document::Struct`             | none                |
| `ConfigurationLoader::Warn`                                                             | `Configuration::Warn`                         | none                |
| `ConfigurationLoader::Test::{Apply,Load,Warn}`                                          | `Configuration::Test::{Apply,Load,Warn}`      | `all(test, proxy)`  |
| `ConfigurationLoader::Test::Resolve`                                                    | `Configuration::Test::Resolve::Precedence`    | `all(test, proxy)`  |
| `ConfigurationLoader::Test::Guard`                                                      | `Configuration::Test::Shared`                 | `all(test, proxy)`  |
| `Configuration::CLI`                                                                    | `Configuration::CLI`                          | `feature = "proxy"` |
| `Configuration::Proxy`                                                                  | `Configuration::Proxy`                        | `feature = "proxy"` |
| `Configuration::Test`                                                                   | `Configuration::Test`                         | `all(test, proxy)`  |
| `Home::{Configuration,Database,Directive,Environment,Hermes,Plugin,Runtime,Tilde,Test}` | `Runtime::Home::*`                            | none                |
| `Preview::Test`                                                                         | `Content::Test::Preview`                      | `test`              |
| `Proxy::Test`                                                                           | `Transport::Test`                             | `test`              |

The load-bearing line is the fourth and tenth rows of table 1: the gate came OFF
the `Configuration` context root and went ON the two leaves that need `clap`
(`CLI`, `Proxy`). Everything else in `Configuration` compiles with
`--no-default-features`, which is the leg `aphrodite-hermes` builds. The one
proxy-dependent item inside the ungated tree keeps its own narrow gate:
`Apply::Global::Rendering`'s `From<&Multi>` impl and the `Multi` import beside
it. Lifting that gate to `Apply` or to the context root is exactly the change
that breaks the `--no-default-features` leg, so it stays where it is.

## 3. Name collisions found, and how each was resolved

| collision                                | where                                                                                                                                                                                              | resolution                                                                                                                                                                                                                                                                                                       |
| ---------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration`                          | `ConfigurationLoader/Configuration.rs` (the model) against `Configuration.rs` (the CLI/file context)                                                                                               | Not two behaviours: the loader's inner module WAS the model. It became `Configuration::Document` (file `Document.rs`, type `Document::Struct`), so the redundant dimension is gone and no item was merged or lost.                                                                                               |
| `Test`                                   | `ConfigurationLoader/Test/` against `Configuration/Test/`                                                                                                                                          | Merged into one `Configuration/Test/`. The loader's `Resolve.rs` became `Test/Resolve/Precedence.rs`, because `Test/Resolve/` already names the proxy knob-family area and the loader's chain is the ungated sibling leaf of the same relation.                                                                  |
| `Guard`                                  | `ConfigurationLoader/Test/Guard.rs` (cwd mutex, three process-global publication guards, state-apply wrapper) against `Configuration/Test/Guard.rs` (`EnvironmentGuard` for the two port env vars) | A genuine collision - same name, different behaviour - so both are kept. The env-var serializer keeps `Guard`; the process-global/state serializer became `Test/Shared/`, the phrase its own module doc already used.                                                                                            |
| `Test` (production arm)                  | `Content/Preview/Test/` is the test-output preview arm, not a test battery                                                                                                                         | The preview battery went to `Content/Test/Preview/`, never to `Content/Preview/Test/`.                                                                                                                                                                                                                           |
| `Runtime` (repeated component)           | `Runtime::Home::Runtime::Fn` - context, relation, then the user-data folder leaf                                                                                                                   | Kept deliberately. The inner `Runtime` is the domain term for the Aphrodite user-data folder (11 call sites plus the docs), and this card moves definitions rather than renaming them; the repeated component is recorded here for a later card.                                                                 |
| `Path` (deviation from the audit sketch) | The sketch put `Configuration/Path/` among the gated parts                                                                                                                                         | No such module exists. The only path family in the tree is `Home`, which is ungated (both crates use it) and is process-global rather than a configuration value, so it went to `Runtime::Home/`. A gated `Configuration/Path/` would either break the hermes leg or invent a boundary the domain does not have. |
