# Rewrite worksheet and comparison cases

Choose a producer and its actual caller. Fill only the fields needed for the
change. The following cases describe expected behavior for review; they are
independent of whether an example was compiled or executed.

```text
Entry point and immediate caller:
What the caller considers success:
Before: inputs -> exit, returned owners, effects in order:
Missing input / declined attempt / ordinary success:
Value owner / allocation owner on each exit:
Tail, checkpoint and cancellation boundary, if any:
After: smallest Rust representation and public signature:
Intentional differences and affected callers:
Discriminating input and expected old/new trace:
```

For example, “rewrite cache lookup” becomes “preserve `Option<Bytes>` at the
storage layer and bypass/miss/hit at the request layer; classify at one
timestamp and hold the lock through peek and promotion or removal.” Compare
an ineligible request, an expired eligible request and a fresh eligible
request with the same body bytes. Observing only response text would miss
the counter and recency differences.

## Choose a distinguishing input

| Domain | Input | Expected observation |
| --- | --- | --- |
| Body | JSON with distinctive whitespace and no eligible replacement | Exact original bytes. Only a selected transformed variant carries savings. |
| Turn | Required “alpha”, optional “beta” and “cc”, limit 4 or 10 | Excess 1 at 4. Ten bytes including the newline at 10. |
| Word | Unsigned 254 plus 3 | Wrap yields 1, check retains the operands, saturate yields 255. |
| Slot | Reserve an eight-byte integer under a one-byte block limit | Original word and reserve error; the tail expression is unevaluated. |
| Batch | First delta succeeds, second overflows, third is pending | Recover returns intermediate value; rollback gives entry; resume applies the saved third delta once. |
| Cache | TTL equality, colliding digest with different canonical identity, bypass | Expired at equality, identities remain distinct, bypass increments neither counter. |
| Inline store | Promote an existing key by overwrite while exceeding the byte budget | Replacement length counted once; the proper LRU entry leaves. |
| Registry | A full registry, running duplicate and stale victim | Duplicate wins, no removal. |
| SSE | A successful chunk followed by an observed error | Count only actual bytes and the observed error; retain the stream error item. |
| ABI string | Valid empty string or interior NUL from the bridge producer | Empty string can own storage. Null is a no-op on release. |
| Core reload | Prior diagnostic followed by a valid false flag | Flag becomes false; diagnostic survives. |
| Watcher | Failed pass versus an applied pass with applied sessions and zero reload requests | Failure keeps watching; second case permits termination. |

Start with adjacent source cases for [turn budgeting](../../../crates/aphrodite/Source/Context/Flow/Test/Budget.rs),
[store](../../../crates/aphrodite/Source/Session/Test/Store.rs),
[cache](../../../crates/aphrodite/Source/Transport/Test/Cache.rs),
[streaming](../../../crates/aphrodite/Source/Transport/Test/Stream.rs),
[registry](../../../crates/aphrodite/Source/Runtime/Poll/Test/Registry/Eviction.rs),
[bridge string ownership](../../../crates/aphrodite-hermes/Source/ABI/Test/FreeString.rs)
and [bridge reload](../../../crates/aphrodite-hermes/Source/Configuration/Test/Reload.rs).
Read the actual assertions before treating a nearby test as coverage.

## Review a macro or allocator change

Expand one success arm and one refusal arm. Mark exactly where each user
expression is evaluated and whether any move, allocation or external effect
is repeated. In the [companion](examples/allocator-flow/main.rs), allocation
refusal precedes construction of the delta list. Stop/discard generates no
resume or rollback method. For an implementation patch, type-check the
supported combinations and use compile-fail cases when absence of a command
is part of the public interface.

For an allocator, inspect alignment, reported block length, compatible
deallocation, failed reservations, zero-sized values, and who retains the
last owner. An address comparison can illustrate storage identity while an
owner keeps one allocation live. Compare performance with allocation counts
or timings on the intended workload if a speed claim is part of the change.

## Migrate by responsibility

Start with one producer/consumer pair. Preserve the existing public, wire
and FFI contracts for a style rewrite. Introduce a stricter render policy, a
waiting grant or a REPL ticket as a separate behavior change. Extract a
shared macro when a second use actually requires its semantics. The right
outcome can be to retain a clear existing enum after explaining exactly
which writes and exits it authorizes.
