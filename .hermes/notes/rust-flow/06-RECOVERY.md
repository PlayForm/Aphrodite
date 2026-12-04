# Derive REPL commands from what the stopped environment owns

A stop contains a reason and a remainder. A suspension additionally contains
an instruction to finish and the work that follows. A checkpoint records the
part of the past that can be reconstructed. Make the deciding methods
consume the ticket. Inspection can borrow it.

## Work backward from a turn-budget decision

The [turn assembler](../../../crates/aphrodite/Source/Context/Flow/Turn.rs)
gathers sections, invokes the budget pass, warns on protected overflow, joins
surviving text and traces the turn. Consider a proposed interactive variant:

| Offered command | Evidence needed | Effect |
| --- | --- | --- |
| Inspect | Borrow of cut and limit | Read size, excess and available choices. |
| Accept | Original sections, cut, limit and tail | Commit the cut, publish once. |
| Resume(n) | Original sections and pending decision | Replan at n; on success continue through join and trace. |
| Rollback | Original sections unchanged during planning | Return the vector and abandon the tail. |

The non-destructive plan makes the original vector a sufficient local
checkpoint. That checkpoint starts after gathering. It promises nothing
about prior effects on the session. A REPL can store an owned session handle
or identity and a version instead of borrowing the mutable session across
the interaction.

```rust
enum BudgetReply { Accept, Raise(usize), RecoverInput }

enum PendingInstruction {
    Budget {
        sections: Vec<Section>,
        keep: usize,
        surviving_bytes: usize,
        limit: usize,
        next: FinishTurn,
    },
}
```

`FinishTurn` can identify the session, protocol revision, pending publication
and owned metadata for its trace. Across process restarts, every saved field
requires a deliberate representation. Serialized values can preserve logical
contents. Recovering a particular live allocation requires an owner in the
host. A serialized raw pointer cannot provide that.

Required “alpha”, optional “beta” and optional “cc” join to 13 bytes. With
limit 4, protected text alone occupies 5 bytes. `Accept` emits “alpha” and
records excess 1. `Resume(10)` emits “alpha\nbeta”. `Resume(4)` produces
another decision. `RecoverInput` returns all three sections. None of these
commands needs to gather twice. The current [production outcome](../../../crates/aphrodite/Source/Context/Flow/Turn/Budget/Outcome.rs)
remains sufficient for the synchronous caller.

## A numeric batch owns a different tail

In [the macro driver](examples/allocator-flow/main.rs), the pending instruction
is an overflowing addition. The tail is an iterator of remaining deltas. The
decision owns the slot, the failed delta, the tail and optionally the entry
word. Starting at `MAX - 3` with `[2, 2, 1]` gives a decision on the second
addition. Recovering gives `MAX - 1`. Wrapping that addition then processing
the remaining 1 gives `MIN + 1`. Rolling back gives `MAX - 3`. Each choice
consumes the same right, so alternatives in a demonstration require
independent executions. [Macro expansion](09-MACROS.md).

## Cancellation and revision changes

Before a pool grant, cancel removes a waiter. Between grant and acceptance,
cancel must restore or reassign capacity. After acceptance the ordinary
lease-return rule applies. After bytes have been emitted, cancellation can
end future work. A saved local state cannot make the receiver unobserve them.

Across process boundaries, implement one-time decisions with host-side
consumption and exclusion if two clients can answer the same ticket. State
the outcome for an expired, consumed or incompatible ticket. A revision-4
ticket needs its original handler or an explicit migration when revision 5
changes the meaning of its answers. The [Strands patch design](https://github.com/PlayForm/Strands/blob/df942be00a4d4bce93f547d7468c2883181ac529/docs/05-open-patches.md)
similarly distinguishes a dispatch rollback from application-state recovery.
