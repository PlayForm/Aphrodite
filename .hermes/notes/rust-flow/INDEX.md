# Rust flow policies: field guide

Use this collection to design a new operation or rewrite one producer and its
caller in either Aphrodite crate. Start with the result the caller can use.
For every other exit, decide who owns the remainder, who can act next and
which effects are already visible.

## Start with the implementation

Read [the macro chapter](09-MACROS.md) alongside [the allocator chapter](10-ALLOCATOR.md).
The [driver](examples/allocator-flow/main.rs) instantiates four body-selection
policies and four arithmetic recovery policies. The driver uses three sibling
modules: [macro definitions](examples/allocator-flow/macros.rs),
[allocator and slot](examples/allocator-flow/storage.rs) and
[body policies](examples/allocator-flow/body.rs). The example lives with these
notes and targets Rust 2024 and Rust 1.100+. The example's standard Rust file
names belong to this standalone crate.

For the next stage, read [Derive undo from the behavior](11-DERIVED-UNDO.md).
Its [second Rust example](examples/derived-undo/main.rs) composes forward rules,
derives the smallest fixed-width predecessor rank per output and reserves
packed journal storage before mutating a caller's batch.

## Find a chapter by the change you are making

| Question | Chapter |
| --- | --- |
| What do missing, declined and successful mean to this caller? | [Contracts and names](01-CONTRACTS.md) |
| What control flow follows from width, signedness and arithmetic policy? | [Behavioral types and lowering](02-TYPES.md) |
| Who owns the value, allocation, lease or C string at each exit? | [Ownership and release](03-OWNERSHIP.md) |
| When do bytes, errors, cache recency and metrics become observable? | [Transport](04-TRANSPORT.md) |
| Which state changes are authorized by an admission or reload decision? | [State transitions](05-STATE.md) |
| What must a suspended REPL or batch own? | [Continuations and recovery](06-RECOVERY.md) |
| How can a composition become a new type or verb? | [Composition and code generation](07-COMPOSITION.md) |
| What would reveal an unintended change during a rewrite? | [Rewrite worksheet](08-REVIEW.md) |
| What Rust does a declaration generate? | [Macro implementations and expansions](09-MACROS.md) |
| Where does allocation happen, fail, survive and get reclaimed? | [Allocator-backed flow](10-ALLOCATOR.md) |
| Can the compiler derive an inverse and its evidence from a forward rule? | [Derived undo](11-DERIVED-UNDO.md) |

## Use it for a patch

For a behavior-preserving rewrite, fill the before/after worksheet from a
real entry point. Follow the relevant domain chapter. Keep the existing API
when it already expresses the needed rights. For a new operation, work
backward from the verbs the caller should receive. An interactive budget
decision needs different state from a production budget pass that proceeds
immediately.

The [overview](../RUST-FLOW-POLICIES.md) contains the three independent
policy tables. Current-behavior examples refer to Development revision
[daa651e5](https://github.com/PlayForm/Aphrodite/tree/daa651e59add5d18653cccbb5d594cd099ee6085).
The macro crate, interactive REPL and proposed Strands lowering are research
designs. Use the existing [functional style](../RUST-STYLE-FUNCTIONAL.md),
[source taxonomy](../../skills/engineering/rust-source-taxonomy/SKILL.md) and
[rewrite playbook](../RUST-REWRITE-PLAYBOOK.md) for production placement and
house conventions.
