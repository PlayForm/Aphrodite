# Author a contract from its exits

Read a leaf with its immediate caller. For each exit complete the sentence
“the caller now owns ___ and may ___.” Record the observable effects just
before the exit. Those two lines usually tell you whether the result belongs
in an ordinary value, a domain enum or a suspended state.

## Derive a policy from body selection

The [selector](../../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/FinalBody/Select.rs)
receives original bytes and an optional compression outcome. The caller needs
one deliverable body. A transformed body additionally carries accounting.
An outcome that stored data but left the content unchanged has no replacement
to render. Re-encoding the original JSON could change the wire bytes.

```text
Input      borrowed Original, owned optional Outcome
Candidate  Outcome contains a replacement
Apply      serialize the replacement once
Ready      Transformed { Bytes, Accounting }
Missing    Original(exact upstream bytes)
Declined   Original(exact upstream bytes)
```

Write this `Body.Select(Render)[Keep, Keep]`. For a caller diagnosing broken
transformations use `[Keep, Stop]`. For a caller requiring evidence of an
attempt but willing to deliver the original on render failure use
`[Stop, Keep]`. For a caller requiring rendered bytes use `[Stop, Stop]`.
The public leaf can continue to be called `Select`.

| Example input | Keep / Keep | Keep / Stop | Stop / Keep | Stop / Stop |
| --- | --- | --- | --- | --- |
| No replacement | Original | Original | Missing | Missing |
| Replacement fails to serialize | Original | Declined | Original | Declined |
| Replacement renders | Rendered | Rendered | Rendered | Rendered |

The fully forgiving variant returns `FinalBody` directly. A diagnostic result
can retain both the serializer error and an owned handle to the original.
The [body macro](examples/allocator-flow/body.rs) generates the four native
signatures and handlers for a dependency-free analogue. Its three strict
policies share a reason enum. Separate reason types could additionally encode
the exact reachable error subset per policy.

## Choose a verb with an ownership consequence

- `Keep` returns the original as a successful value. `Skip` omits an optional
  effect and continues with the surrounding work. A skipped cache insert
  still leaves a response to emit.
- `Stop` returns a reason and a remainder. A parent can interpret a local
  stop as successful fallback.
- `Suspend` retains unfinished work. `Resume` continues it. `Retry` re-enters
  the failed operation and can repeat earlier effects.
- `Recover` returns the last usable value. `Rollback` restores a named
  checkpoint. Give each a consuming receiver when the decision is single-use.

## Choose where ownership crosses the attempt

An attempt borrowing `&Source` can leave `Source` available for either
handler. If an attempt consumes `Source` and recovery promises the original,
its failure must return the original or enough evidence to reconstruct it.
Specify whether equal content is sufficient or whether allocation identity
is part of the promise. A borrow alone cannot undo interior mutations or I/O.

For production, retain the established leaf address, local aliases and
kind-named export. The type can supply the next caller with a stronger,
smaller vocabulary. The [body type](../../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/FinalBody.rs),
for example, allows accounting to be inspected before its consuming
`Payload(self)` method moves the chosen bytes out.
