# Make primitive behavior generate control flow

Specify carrier, width, signedness, operation, boundary behavior and retained
evidence. Then choose a backend representation. A fixed-width counter and a
pointer-sized index have different cross-target contracts.

## One operation, four exits

With unsigned eight-bit input 254 and fixed delta 3, wrapping addition returns
1. Subtracting the known 3 modulo 256 recovers 254. Checked addition can
return `Overflow { Prior: 254, Delta: 3 }`. An asking policy can return that
same evidence together with a continuation. Saturating addition returns 255.

For this fixed delta, 252, 253, 254 and 255 all saturate to 255. Reversing
the result requires distinguishing four inputs, so a two-bit receipt is
sufficient on that boundary. An overflow flag still merges three of them.
Below the boundary, subtraction suffices. The two-bit argument depends on
the fixed delta and does not generalize to every saturation policy.

```rust
struct Overflow { Prior:u8, Delta:u8 }

fn Advance(Prior:u8, Delta:u8) -> Result<u8, Overflow> {
    Prior.checked_add(Delta).ok_or(Overflow { Prior, Delta })
}

impl Overflow {
    fn Recover(self) -> u8 { self.Prior }
    fn Wrap(self) -> u8 { self.Prior.wrapping_add(self.Delta) }
}
```

These methods settle one failed addition. A whole batch needs a tail with
the remaining items. See [the generated counter](09-MACROS.md). Offer a
widening command only if the next consumer accepts a wider number or an
adapter defines the narrowing failure.

## Two production budgets have different arithmetic contracts

The [preview remainder](../../../crates/aphrodite/Source/Content/Budget/Remainder.rs)
uses a signed remainder, charges signature length plus one separator, then
returns `Break(())` when the result is zero or negative. The item that exhausts
the budget has already been admitted. With 7 remaining and length 6 the item
is retained and the scan ends. Rejecting an oversized item before admission
would change the last item the user sees. A proposal to support a larger
range must also address the existing conversions to `isize`.

The [turn budget](../../../crates/aphrodite/Source/Context/Flow/Turn/Budget.rs)
measures joined sections. Two sections of lengths five and four require ten
bytes including one newline. A required section prevents trimming across it.
The caller reports protected overflow and still emits the surviving text.
The two contracts agree that bytes matter. They disagree about when an item
is admitted and what exhaustion means. Factor only the shared behavior.

## Cross-reference native and Wasm

For unsigned 64-bit checked addition, Rust can use `u64::checked_add`. In a
core Wasm lowering, compute the modular sum with `i64.add` and test carry by
unsigned comparison `sum < left`. Signed overflow occurs when inputs share a
sign and the modular result has the opposite sign. Generate the same stopped
operands on both targets wherever recovery is promised. A bare trap has no
return payload for that caller.

Compare `u64::MAX + 1`, `i64::MAX + 1`, `i64::MIN + (-1)` and `-1 + 1`
when reviewing a backend. Use an explicit wire width and checked target
conversion for a portable limit that will later index a buffer. For the API
surface, see [Rust integers](https://doc.rust-lang.org/std/primitive.u64.html)
and [Wasm types](https://webassembly.github.io/spec/core/syntax/types.html).
