# Derive undo from the behavior

The first [macro example](09-MACROS.md) makes `undo = entry` an author choice.
This second example takes a forward operation, the observation visible to its
caller, and a maximum number of undo bits. A finite-domain compiler derives the
receipt and inverse, or rejects a budget too small to honor the promise.

Start with [the declarations and driver](examples/derived-undo/main.rs).
The [finite map compiler](examples/derived-undo/algebra.rs) groups predecessors,
the [macros](examples/derived-undo/macros.rs) specialize the Rust interface, and
the [batch engine](examples/derived-undo/batch.rs) reserves journal storage and
applies a batch in place. It shares the [allocator implementation](examples/allocator-flow/storage.rs)
with the earlier example. These four new files form a standalone Rust 2024 crate
root targeting Rust 1.100+. The example is a research backend for the notes.

## Write only the forward rule

```rust
behavior!(SAT3, domain = 256, |x| x.saturating_add(3));
const TWICE: Map = SAT3.then(SAT3);
reversible!(twice, map = crate::TWICE, budget_bits = 3);
```

`then` composes the maps before the analysis runs. The compiler scans legal
inputs in ascending order, groups them by output, and gives each input a rank
inside its group. The rank and the output together identify the input. The
author supplies neither an undo procedure nor a list of fields to log.

For a total function on a nonempty finite domain, define the predecessors of
an output `y` by `P(y) = { x | f(x) = y }`. For a reachable `y`, the fixed
width required to encode its predecessor index is:

```text
bits(y) = ceil(log2(|P(y)|))
worst   = max over reachable y of bits(y)
```

Necessity follows because a decoder must distinguish every member of that
group. Sufficiency follows by indexing the members. An unreachable output
has no valid predecessor. A singleton group needs zero bits. This is a
sharp bound for a single fixed-width rank conditional on the known output.
Entropy coding under a distribution or joint encoding across an entire batch
is a different optimization problem.

### Why composition changes the result

- A byte rotation is a permutation. Every output has one predecessor. Its
  receipt uses zero bits even though its forward operation changes the byte.
- One saturating `+3` maps 252 through 255 to 255. It needs two bits on that
  output. Ordinary outputs each have one predecessor.
- Two saturating `+3` steps map 249 through 255 to 255. Seven predecessors
  need three bits. A worst-case fixed-width log built by allocating two bits
  to each step would budget four. On inputs below the saturation boundary the
  fused result needs zero bits.

A `budget_bits = 2` declaration for `TWICE` fails its constant assertion.
This failure has a concrete witness: seven possible originals compete for
four code words. It cannot be fixed by moving the same information into a
differently named type.

## What Rust checks during compilation

`behavior!` builds a constant forward map. `reversible!` derives a codec and
emits a distinct law tag, an allocator-generic `apply` entry point and two
constant assertions. One enumerates every legal input, checks the specified
forward result, decodes its rank back to the input, recounts the groups and
checks the worst-case bound. The other checks the author's bit budget.
Rust's [constant evaluation](https://doc.rust-lang.org/reference/const_eval.html)
turns a failed assertion in this context into a compilation error.

The generated `Ticket<Tag,A,B>` privately owns the result and receipt.
`view(&self)` lends a read-only slice. `undo(self)` restores the input in
place. `commit(self)` retains the result and releases the journal. Both
deciding operations consume the ticket. Its law tag ties decoding to the
same immutable codec used by the forward pass. The pure transition has
finished, so there is no unfinished instruction to resume.

## Connect the proof to an allocator

For initial values `[7, 249, 250, 255]`, the composed forward result is
`[13, 255, 255, 255]`. The journal requires `0 + 3 + 3 + 3 = 9` bits, so
the engine requests two bytes. Here is the full order:

1. Borrow the original vector. Check domain membership and sum the exact
   per-output widths with checked arithmetic.
2. Reserve that many bytes rounded up in a separate allocator-backed vector.
   A domain error, bit-count overflow or failed reservation returns the
   original vector before the first write.
3. Traverse the data again. Pack each rank into the journal and replace its
   input with the forward result. The input vector keeps its allocation.
4. On undo, read the current output to determine how many bits to consume.
   Decode the predecessor, restore the element in place, then release the
   journal. On commit, release the journal and return the transformed vector.

`LayoutLimit(1)` refuses the two-byte journal. The driver retries using the
returned original vector and `LayoutLimit(2)`. A rotation uses an empty
journal and can use `LayoutLimit(0)`. The receipt-bit bound describes live
journal payload. Static codec tables and vector/ticket metadata have their
own memory costs. This implementation uses linear passes over the batch and
a constant table over the byte universe. For a tiny batch, keeping an old
byte per item may well cost less overall.

## Apply it to an Aphrodite decision

The input universe for this model is four request classes: bypassed, eligible
and absent, eligible and expired, eligible and fresh. Collapse a poisoned
storage lookup into absence if including it. The model omits identities,
payload bytes and clocks. It asks which class was observed, once.

| Observation retained by the caller | Largest indistinguishable group | Worst undo bits |
| --- | --- | --- |
| Payload present? | Bypassed, absent, expired | 2 |
| Request verdict: bypass, miss, hit | Absent, expired | 1 |
| Verdict plus whether a present entry was evicted | Every class is distinct | 0 |

All three observations are compiled by the same macros in the driver. This
changes the programming model: a schema author can expose one more real fact
or pay to retain it privately. The compiler derives the cost of either choice.

The [cache reader](../../../crates/aphrodite/Source/Transport/Cache/Get.rs) can
remove an expired entry or promote a fresh one. The
[request resolver](../../../crates/aphrodite/Source/Transport/Cache/Lookup/Resolve.rs)
can update metrics and return a response. Recovering a request *class* does
not reconstruct an evicted payload, its recency, or already-published
telemetry. State rollback needs those additional inputs, a checkpoint and a
concurrency contract. The example makes no calls into the live cache.

## Extension to larger programs

The current compiler decides finite, total, deterministic functions on up to
256 byte-valued inputs. It uses no solver. A plausible next backend would
handle fixed-width machine words symbolically. Given proposed forward,
evidence and inverse terms, a bit-vector solver could seek a counterexample
to `inverse(f(x), evidence(x)) == x` for every legal input. A failed search
for one candidate in a chosen grammar would not establish a general optimum.
An exact lower-bound claim requires a separate collision argument.

For an effectful operation, add read/write/consume effects and a declared
observation boundary before allowing reordering or undo. For a suspension,
also derive the live variables needed by the continuation. These are separate
proof obligations. The human supplies what counts as success, which effects
may occur, and which state must be recoverable. Compilation can then
determine the evidence needed to satisfy that contract. For historical
background on logical reversibility and retaining information, see
[Bennett's original paper](https://www.cs.princeton.edu/courses/archive/fall04/cos576/papers/bennett73.html).

To type-check this sample with the adjacent shared storage module, use
`rustc --edition=2024 --emit=metadata main.rs` from its directory with Rust
1.100 or newer. The driver's assertions express expected runtime behavior;
the constant assertions are evaluated whenever the program type-checks.
