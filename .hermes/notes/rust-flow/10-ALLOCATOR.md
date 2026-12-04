# Implement allocator-backed flow

[storage.rs](examples/allocator-flow/storage.rs) contains a concrete
implementation of Rust's `Allocator` trait, a fallible slot constructor and
two ownership states. The [counter macro](examples/allocator-flow/macros.rs)
carries that storage through every result. The
[driver](examples/allocator-flow/main.rs) shows the decisions in order.

## Choose the guarantee an allocator can enforce

`LayoutLimit(64)` allows a single allocation request of at most 64 bytes.
Successful layouts delegate to `System`. The wrapper reports the requested
length and preserves alignment. A total byte quota would require accounting
across still-live blocks, including successful and failed reallocations.
The example promises a per-block limit.

```rust
unsafe impl Allocator for LayoutLimit {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() > self.0 {
            return Err(AllocError);
        }
        let block = Allocator::allocate(&System, layout)?;
        Ok(NonNull::slice_from_raw_parts(block.cast::<u8>(), layout.size()))
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe { Allocator::deallocate(&System, ptr, layout) }
    }
}
```

The unsafe contract is local to the forwarding boundary. Moving the wrapper
leaves accepted blocks in the System allocation domain. A layout fitting
the narrower reported block also fits its backing allocation; deallocation
must receive a currently live block from that domain. Zero-size requests
follow the `Allocator` interface. A vector of zero-sized elements can satisfy
capacity without requesting a heap block, so choose a nonzero-sized word
for an example that observes reservation refusal.

## Reserve before committing to a computation

The private representation is a `Vec<T,A>` holding zero or one values.
Construction requests capacity fallibly before inserting the value:

```rust
let mut cell = Vec::new_in(allocator);
if let Err(reason) = cell.try_reserve_exact(1) {
    return Err(ReserveFailure { value, reason });
}
cell.push(value);
Ok(Slot(cell))
```

A request to reserve an `i64` under a one-byte limit returns the original
integer and the reservation reason. After success, `Slot` always has one
element. `Vacant` is empty and has room for that element. Private fields
prevent safe callers from shrinking the vacancy, changing the allocator or
pushing a second element behind the type's back.

| Value / allocation | Generated method | Result |
| --- | --- | --- |
| Keep / keep | `take` | Value and vacant slot; both owners survive. |
| Keep / release | `extract` | Value; vacant vector dropped in its allocator domain. |
| Release / keep | `clear` | Vacant slot; value destroyed. |
| Release / release | `dispose` | Unit; value and vector dropped. |

```rust
let (word, vacant) = slot_policy!(slot, value = keep, allocation = keep);
let slot = vacant.fill(word);
let vacant = slot_policy!(slot, value = release, allocation = keep);
vacant.reclaim();
```

Each macro arm evaluates the slot expression once. Filling a vacancy uses
retained capacity. The same dual-owner transition can be implemented with
`Box::take` and `Box::write` for an already-owned, movable boxed value. The
one-element vector makes fallible reservation explicit. Exclude move-out
methods from a pinned, address-sensitive type.

## Follow one allocation

1. Reserve an `i64` slot with `LayoutLimit(64)`. Take and refill it. The
   occupied slot has the same live address.
2. Start the generated `review` flow at `i64::MAX - 3` with `[2, 2, 1]`.
   The first increment succeeds. The second produces a waiting decision
   with prior `MAX - 1`, pending delta 2 and a suffix containing 1.
3. Spend the ticket on `resume_wrapping`. The pending addition gives `MIN`.
   The saved suffix gives `MIN + 1`. Counter writes use the same allocation.
   The input vector of deltas uses its own ordinary allocator.
4. In a separate run, spend the waiting remainder on `rollback`. The entry
   word is restored into the same slot. `dispose` relinquishes it. No method
   can be called on the consumed owner.

Recovering value and place is possible here because both survived. After
`reclaim`, a new allocation can request storage again; it has no claim on the
old object. A borrowed pointer in the driver is used solely to compare
addresses while an owner keeps the allocation live. The actual right to
release remains in the slot. Refer to the [allocator trait](https://doc.rust-lang.org/std/alloc/trait.Allocator.html),
[fallible reserve](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.try_reserve_exact)
and [Rust 1.100 release](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/).
