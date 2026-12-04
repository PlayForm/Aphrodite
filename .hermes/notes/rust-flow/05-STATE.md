# State transitions across the core and Hermes bridge

For a mutable operation, write the pre-state, decision, affected fields and
post-state. Identify whether the state can change between the decision and
the write. This catches errors that the type of the input value alone cannot
express.

## Poll admission: duplicate precedes eviction

[Room resolution](../../../crates/aphrodite/Source/Runtime/Poll/Registry/Room/Resolve.rs)
checks for the same command identity on a running task first. If found, it
returns duplicate even when full. Otherwise a nonzero bound and current
length determine whether a victim must leave.
[Priority](../../../crates/aphrodite/Source/Runtime/Poll/Task/Status/Rank.rs)
ranks stale first, done or failed next, running last. Earlier position breaks
ties. [Admission](../../../crates/aphrodite/Source/Runtime/Poll/Registry/Admit.rs)
applies a single removal and insertion when eviction is needed.

| Pre-state | Decision | Observable result |
| --- | --- | --- |
| Same identity already running | Duplicate | Registry unchanged. |
| Same identity only on a finished record, room available | Free | New record appended. |
| Full, new identity, stale entries at 1 and 3 | Evict(1) | Older stale record removed; return its label. |
| Full, all running, no duplicate | Evict(0) | Oldest running record removed, new record appended. |

Do not spend a victim during the probe. The public return value distinguishes
admitted, duplicate and eviction with a label. The source also handles an
absent victim defensively. Under the documented input invariant, a full
registry with nonzero capacity contains at least one entry. Preserve the
fallback or establish that a stronger replacement type covers all callers.

The current operation has exclusive access while applying its decision. If a
proposed REPL pauses after choosing a victim, remember its stable identity
and registry revision or re-resolve on resume. An old index can designate a
different task. See the [capacity](../../../crates/aphrodite/Source/Runtime/Poll/Test/Registry/Capacity.rs)
and [eviction](../../../crates/aphrodite/Source/Runtime/Poll/Test/Registry/Eviction.rs)
cases.

## Reload: authority to write a particular field

The [core assessor](../../../crates/aphrodite/Source/ABI/Configuration/Reload/Assess.rs)
reads and parses before the session lock. Empty or unreadable paths are
silent. Missing or unusable keys are omitted. Invalid TOML warns and carries
a diagnostic. A valid Boolean includes false. The
[applier](../../../crates/aphrodite/Source/ABI/Configuration/Reload/Apply.rs)
consumes the assessment:

```text
Unreadable, Omitted -> keep enabled, keep prior diagnostic, reply None
Invalid(message)    -> keep enabled, store message.clone(), reply Some(message)
Ready(enabled)      -> set enabled, keep prior diagnostic, reply None
```

Start a comparison with an old diagnostic and a new valid false flag. The
flag must become false while the error survives. Invalid TOML needs one
clone because the session and the caller each own a diagnostic. A shared
“clear on success” epilogue or a parse under lock changes the contract.

## An inner failure can mean “keep watching”

The [bridge watcher applier](../../../crates/aphrodite-hermes/Source/Session/Watcher/Apply.rs)
broadcasts the parse diagnostic on failure. On a valid document it applies
global configuration and broadcasts the session reload. Its outer
[continue decision](../../../crates/aphrodite-hermes/Source/Session/Watcher/Continue.rs)
keeps watching after a failed pass. For an applied pass it continues when
`Reload > 0` or `Applied == 0`. With an applied session and zero reload
requests it can finish. A stop or closed event also ends the
[watch loop](../../../crates/aphrodite-hermes/Source/Session/Watcher/Run.rs).

If a rewriter simply propagates every inner failure with `?`, the wrong
computation can terminate. Give the document operation and the watcher
separate exit contracts before condensing them into one public verb.
