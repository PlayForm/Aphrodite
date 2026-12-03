# Reference integrity sweep after a relocation

Answers: which `crate::` references no longer resolve, how to tell a moved root
from a moved middle segment, and which compile targets actually prove the sweep.

## Why the compiler's list is not the list

rustc reports the errors its resolution order reached, then stops. A relocation
that breaks one import in twelve files gives you three sites and a summary line.
Treat the reported sites as the START of the sweep, never as its scope.

## Procedure

1. Repoint each reported site against the tree, not against the path the card
   suggests. `ls` the candidate directory and confirm the module that OWNS the
   item; a card's "resolves to" column is a hypothesis written before the tree
   was read.
2. Sweep every context the migration emptied, by name:

    ```
    for p in 'crate::Preview::' 'crate::Proxy::' 'crate::ConfigurationLoader::' 'crate::Home::'; do
      echo "=== $p"; grep -rn "$p" crates/ --include=*.rs; done
    ```

    Cover both crates plus `tests/`, `examples/` and `benches/`; a grep rooted
    at `crates/` does all three.

3. Judge each hit against the tree. A hit is a defect only when the named item
   no longer lives at that path. A context that still exists is not stale: a
   reference into an item that is still inside it stays, even if that context is
   scheduled for consolidation by a later card.
4. Run the compiler over EVERY target, not the lib alone (see below), and
   re-grep the four prefixes for zero unexplained hits.

## The root that survives

An E0433 on `A::B::C` does not mean `A` moved. A root can survive as an almost
empty module - `Preview.rs` reduced to `#[cfg(test)] pub mod Test;` - while the
subtree the caller wanted (`Line`) moved into another context. The path still
parses, so nothing fails at the import statement; the failure is at the item.

Resolve segment by segment:

| What the tree shows                  | Fault                            | Repair                                      |
| ------------------------------------ | -------------------------------- | ------------------------------------------- |
| root missing entirely                | root renamed or relocated        | repoint the whole path                      |
| root present, middle segment absent  | subtree moved to another context | repoint from the new context, keep the tail |
| root and middle present, item absent | item renamed or kind-collapsed   | repoint to the item's new name              |

## The alias that shadows its own module

A const or static aliased under its module's name is legal Rust (E0255 is a
TYPE-namespace rule) and is the correct repair when the body uses the name BARE.
It is wrong when the body walks a path through it:

```rust
// broken: `Parameters` in scope is a const, so `Parameters::Const` cannot resolve
use crate::Content::Maximum::{Parameters::Const as Parameters, Signature::Const as Signature};
let Exact = "a".repeat(Parameters::Const);   // E0433: declared as a constant, not a type

// correct: import the module and let the path carry the kind
use crate::Content::Maximum::{Parameters, Signature};
let Exact = "a".repeat(Parameters::Const);
```

The first segment of a multi-segment path resolves in the type namespace, and a
const is not a type. Pick the form by how the body NAMES the item, not by which
form compiles in isolation.

A `static` inside a registry has the same shape: when the body calls
`Handles.Remove(Identity)`, the import is
`use ...::Handle::Registry::Handles::Static as Handles;`. That bug is not
local - every file that imports the static the same way has it. Grep the
static's module path across the crate rather than fixing the one reported file.

## The gate that cannot see the tests

`cargo check -p <crate> --all-features` compiles the lib and nothing else.
`#[cfg(test)]` modules are not built, so an E0433/E0425 inside a test module is
invisible to a gate that greps that command's output - it reads `0` while the
defect survives, and the next card rediscovers it one error at a time.

```
cargo check -p <crate> --all-features --all-targets --message-format=short 2>&1 | tee /tmp/refs.log
grep -cE 'E0433|E0425' /tmp/refs.log      # must be 0
```

`--all-targets` adds lib tests, integration tests, examples and benches. Keep
both runs: the lib-only run is the card's stated gate, and the all-targets run
is the evidence that the gate means what it claims. Report the remaining total
from the lib run separately - unrelated classes (missing `include_str!` assets,
variant naming, ambiguous associated types) are other cards' work, and folding
them into "reference integrity" hides which card still owns them.

## A hit inside a comment

A doc comment naming a function that no longer exists anywhere is not a compile
defect, but it is still a stale reference: it tells the next reader to call
something that is gone. Name it in the handoff with the live path beside it, and
leave the line unedited when the card scopes you to `use` repairs - a comment
edit widens the diff into a file the card did not grant.

## Anti-patterns

- Deleting a `use` line because it matched a grep. Check the item first; a
  context that still owns the item makes the line correct.
- Trusting a lib-only `cargo check` as proof that references resolve.
- Rewriting a body identifier to match a new file name. Alias the import so the
  body stays byte-identical; the alias is the whole point.
- Fixing the one reported file of a repeated import shape. Sweep the crate for
  the module path.
