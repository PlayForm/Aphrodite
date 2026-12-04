# Model the value, its storage and the authority to use it

Specify what survives a transition. Taking both a value and its vacant slot
allows an exact fill into the same allocation. Extracting only the value
allows a later insertion into fresh storage. Clearing a value leaves a slot
for a new value. Disposing both ends the ownership obligation. These four
operations accept different inputs and return different types. The
[allocator implementation](10-ALLOCATOR.md) gives them concrete Rust bodies.

## A replacement can imply other evictions

[Put](../../../crates/aphrodite/Source/Session/Store/Put.rs) owns the incoming
key and string. It subtracts any old content length, adds the replacement,
updates the map and recency, then enforces the entry count and byte bounds.
[Get](../../../crates/aphrodite/Source/Session/Store/Get.rs) promotes a key and
returns a cloned string. [Evict](../../../crates/aphrodite/Source/Session/Store/Evict.rs)
removes least-recently-used entries, bounded by the initial order length.
[Set](../../../crates/aphrodite/Source/Session/Store/Set.rs) reapplies the
bound immediately after changing the budget.

Start with A = “aa” and B = “bbb”, A older, under a six-byte budget. Replacing
A with “aaaa” brings retained content to seven bytes before eviction. The
replacement promotes A, so B is the victim and four bytes remain. Adding
the new length without subtracting the old one breaks the byte invariant.
Evicting before promotion can choose the wrong victim.

A proposed reversible `Put` needs the old entry, every victim, their recency
positions, and exclusive or version-checked restoration. Saving the previous
counter alone cannot restore the map. A preview could instead plan against
a snapshot and commit after a version check. Remember that a read can change
LRU order between planning and commit.

## C strings have a named allocator domain

The Hermes [producer](../../../crates/aphrodite-hermes/Source/Guard/ToC.rs)
constructs a `CString` and transfers ownership outside Rust. An interior NUL
yields null. An empty string can be a valid non-null owned result. Return a
bridge string to the [bridge free export](../../../crates/aphrodite-hermes/Source/ABI/FreeString.rs).
The core has its own documented [free export](../../../crates/aphrodite/Source/ABI/FreeString.rs).
Preserve exported names, calling convention, null behavior and allocation
domain when rewriting an internal owner.

```text
Encode("ok")  -> owned bridge string
Read(owner)   -> borrowed bytes while owner lives
Release(owner)-> return the original unmodified pointer to the matching export once
Release(null) -> done
```

An internal binding can hold the pointer and matching release operation in a
non-copyable owner. External callers still receive the existing ABI. The
[round-trip cases](../../../crates/aphrodite-hermes/Source/ABI/Test/FreeString.rs)
cover valid consumption. Releasing spends the owning claim.

## A waiting pool has a separate grant

For a proposed fixed pool with N exclusive slots, maintain
`free + leased + resetting + granted = N`. Queued waiters without a grant own
zero slots. If A releases, reset can restore the reuse invariant, then the
pool can reserve that slot for B. If B cancels before accepting, reclaim or
reassign the grant. After B accepts, B owns a lease and ordinary lease return
applies. Accept and cancel must consume the same grant mutually exclusively.

A scheduler that merely wakes B can let another waiter get the slot first.
Expose `RetryAcquire` for a wakeup and `AcceptGrant` for an actual reservation.
A session releasing a shared `Bytes` claim has a different rule again: the
response may still own another handle. Give each of these protocols a
distinct postcondition at the memory boundary.
