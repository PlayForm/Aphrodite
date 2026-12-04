# How one schema authors another operation

The [macro companion](09-MACROS.md) performs compile-time construction. A
Strands interpreter could further assemble new contracts at runtime using a
typed description. Rust expands the macro while building the crate. A REPL
can later instantiate and interpret a descriptor or request a new compiled
artifact. A runtime descriptor and a native Rust macro have different
execution times and different authority.

## Describe what the next author needs

Record the input types and their ownership modes, a candidate condition, the
operation, a typed payload for each exit, authorized effects, recovery
evidence and a revision. One possible descriptor is:

```text
Advance<int64, checked>
    input    slot: own Slot<int64,A>, delta: copy int64
    done     own Slot<int64,A>
    overflow own Slot<int64,A>, failed delta
    effect   write the occupied value on successful addition
    inverse  subtract known delta on the successful arithmetic edge
```

`Then` connects compatible outputs and inputs. `Otherwise` consumes a
particular refusal. `Suspend` retains live resources and the remaining
program. `Condense` makes the resulting contract available as one verb after
its behavior has been reviewed.

## Derive a batch from its element

1. Bind the element's value and allocator parameters to the batch slot.
2. Connect `Done(slot)` to the next item. No remaining delta means success.
3. On overflow, either stop with the slot and failed delta or save the
   iterator for a later answer. This choice determines whether the output
   includes a continuation field.
4. Choose a checkpoint. An entry word can restore an arithmetic-only batch.
   A cache insertion or external publication would require different evidence.
5. Emit only reachable exits and commands. The
   [counter macro](examples/allocator-flow/macros.rs) generates one enum for ask
   and another for stop. Only the entry-evidence variants have rollback.

A checker may allow consumption of the same slot on alternative branches
where exactly one branch runs. Two simultaneous reclaim operations would
require two owners and must be rejected. A wider numeric result cannot
feed a continuation accepting only `i64` without an adapter that accounts
for possible narrowing. Matching value labels alone is insufficient.

## Target the same descriptor in three places

| Target | Lowering |
| --- | --- |
| Native Rust | Concrete enums, moves and consuming methods; allocator type carries the storage domain. |
| REPL | A validated graph holds copyable descriptions. A host instance owns actual slots and one-use tickets. |
| Wasm component | Owned resource handles carry authority. Call-scoped borrowed handles permit inspection. Preserve signed arithmetic and failure exits at the boundary. |

See the [WIT resource model](https://component-model.bytecodealliance.org/design/wit.html).
Strands' [Rail design](https://github.com/PlayForm/Strands/blob/8d5be4c187c7073d1b1b9d5d1224eb0737ee5b3f/Framework/Design/14-protocol-rail.md)
supports condensing and lifting a composite. Its [current pure executor](https://github.com/PlayForm/Strands/blob/8d5be4c187c7073d1b1b9d5d1224eb0737ee5b3f/Example/Rail/Source/Enact/Execute/Fn.rs)
clones graph values during input resolution. A copyable slot description can
travel through that graph. A unique right to deallocate needs a consuming
host boundary or an ownership-aware evaluator.

## Know when generation has finished

Reuse an existing artifact when a normalized descriptor with identical
dependencies, effects and policies reappears. Two alternating descriptors
form a cycle. Expose both or stop at a construction budget. Keep runtime loop
state in the instance and schema evolution in versioned descriptions. The
recursive composition then needs neither self-modifying machine code nor a
cyclic Rust module tree.
