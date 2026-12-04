# Writing Rust from outcomes, ownership and recovery

Use this guide when adding a Rust operation or rewriting an existing one in
either Aphrodite crate. Start with what the caller considers success. For each
way the operation can exit, state who owns the result, who can act next, and
which observable effects have already happened. Lower that description to the
smallest Rust interface that expresses it. Sometimes the answer is the existing
`match`.

The bracket notation below is design notation. The Rust snippets are source
excerpts or illustrative lowerings with local imports elided. Apply the method
by hand today. A future Strands generator could consume the same descriptions.
Source references use the Development baseline
[`daa651e5`](https://github.com/PlayForm/Aphrodite/tree/daa651e59add5d18653cccbb5d594cd099ee6085).
For placement and spelling use the
[source taxonomy](../skills/engineering/rust-source-taxonomy/SKILL.md). For
existing control-flow idioms consult the
[functional style](RUST-STYLE-FUNCTIONAL.md) and
[rewrite playbook](RUST-REWRITE-PLAYBOOK.md).

## Start with the macro and allocator implementation

The [field guide](rust-flow/INDEX.md) includes a [finite-domain undo compiler](rust-flow/11-DERIVED-UNDO.md) and a standalone
[four-file Rust example](rust-flow/examples/allocator-flow/main.rs). The
[macro definitions](rust-flow/examples/allocator-flow/macros.rs) compose
selection, fallible reservation and recovery. The [allocator](rust-flow/examples/allocator-flow/storage.rs)
implements Rust's `Allocator` trait and owns the counter's backing storage.

```rust
counter_flow!(review: i64, overflow = ask, undo = entry);
let step = run_in!(review, allocator = LayoutLimit(64),
    initial = i64::MAX - 3, deltas = vec![2, 2, 1]);
```

See the [expansion](rust-flow/09-MACROS.md) for what the caller receives after
overflow, and [allocator walkthrough](rust-flow/10-ALLOCATOR.md) for which
resource survives each answer.

## A recipe for a leaf and its caller

1. **Read both sides.** Follow a normal entry point into the leaf and its
   immediate consumer. Record returned values, errors, byte identity, ordering,
   lock scope and effects such as counters, logging and cache promotion. For a
   new feature, write one successful trace and one boundary trace first.
2. **State the goal at each level.** A serializer succeeds by producing bytes.
   The proxy can succeed by serving the exact upstream bytes after serialization
   declines. Decide which level interprets each exit.
3. **Fill in the three policy tables below.** Use a dash for an unreachable
   exit. Treat an empty collection, false flag or zero as a valid value wherever
   its type and contract allow it. Give each observable difference a home.
4. **Lower a single operation.** Prefer an existing enum, `Option`, `Result`,
   `ControlFlow`, a move, or a borrow. Introduce a domain enum when its variants
   carry different rights or trigger different effects. Put a continuation in a
   struct only when unfinished work actually escapes the call.
5. **Compose through the real caller.** Move a handle when there is one owner.
   Borrow it for inspection before consuming it. Clone at the point where a
   second owner becomes necessary. Update counters at the event they measure.
6. **Compare traces and label changes.** Match every previously observable exit
   and effect. Record a proposed new policy (waiting, retrying, changing limits
   or rolling back) separately from a behavior-preserving rewrite. During an
   implementation change, exercise the direct caller and the distinguishing edge
   cases. Keep public, FFI and wire contracts intact unless their change is part
   of the task.

For a pure or total leaf, the policy description can fit in a sentence. Put a
new shared abstraction at the point where several callers depend on the same
contract. Keep an existing clear leaf when the proposed wrapper only renames its
Rust expression.

## Three independent pairs of decisions

### Selection: missing input × declined attempt

`Select(Source, Candidate, Apply)[Missing, Declined]` has three reachable paths.
An absent candidate runs the first handler. An eligible candidate runs `Apply`
once. A declined attempt runs the second handler. A successful attempt returns
its result. The source must still be owned or recoverable wherever a handler
promises to keep it. Effects performed by `Apply` have their own contract.

| Missing / Declined | Keep                                     | Stop                                                      |
| ------------------ | ---------------------------------------- | --------------------------------------------------------- |
| Keep               | Deliver the original in either case.     | Absence is ordinary. A broken candidate returns a reason. |
| Stop               | Require an attempt. Permit its fallback. | Only an applied result succeeds.                          |

`Keep` supplies the original as a successful result. `Skip` omits an optional
side effect and continues with the surrounding work. `Stop` returns the reason
and specified remainder. `Ask` or `Wait` needs a saved continuation and a real
source of answers or notifications. A wakeup allows a retry. An exclusive grant
allows a waiter to take the reserved resource. Define cancellation for a grant
that has been issued but has yet to be accepted.

### Ownership: keep the value × keep the allocation

For an exclusively owned, movable value in a reusable slot, write down the
postcondition before choosing a verb.

| Value / Allocation | Keep storage                                                           | Release storage                                        |
| ------------------ | ---------------------------------------------------------------------- | ------------------------------------------------------ |
| Keep value         | `Take` returns the value and the vacant slot. `Fill` can reunite them. | `Extract` returns the moved value.                     |
| Release value      | `Clear` destroys the value while preserving vacant storage.            | `Dispose` destroys the value and relinquishes storage. |

`Box::take` and `Box::write` implement the first cell for a movable boxed value
on Rust 1.100. Choose a borrow or an in-place update when that already satisfies
the identity contract. For a pinned address-sensitive value, exclude any
operation that would move it out. A shared `Bytes` or `Arc` handle follows a
different contract: releasing one claim can leave other owners alive.
Distinguish `Release` (give up a claim), `Reclaim` (resource manager may reuse
storage) and `Deallocate` (return a block under its allocator's contract).
Reconstructing old contents or the same allocation requires retained evidence or
ownership.

### Recovery: retain remaining work × retain undo evidence

|                            | No undo evidence                    | Undo evidence retained                         |
| -------------------------- | ----------------------------------- | ---------------------------------------------- |
| No remaining program       | Recover surviving values or finish. | Roll back to the named checkpoint.             |
| Remaining program retained | Resume with an answer.              | Offer resume or rollback as consuming choices. |

A **tail** owns the pending instruction, required inputs and remaining work.
Undo evidence covers a named, completed prefix. A saved original is sufficient
for some operations. A changed counter, an emitted log entry or bytes already
sent to a client each require their own effect semantics. A rollback of one
value makes a promise about that value.

Use `Inspect(&self)` for an observation, `Resume(self, Answer)` to continue,
`Retry` to re-enter an operation, `Recover(self)` to extract the current usable
value and `Rollback(self)` to restore a checkpoint. Expose a verb only when its
required fields survive. Consume a one-use ticket on each deciding path. An
in-process ticket may capture owned state in a closure. A longer-lived REPL
ticket needs a representable instruction position, compatible protocol revision
and owned resources or resolvable host handles. End the session borrow before
waiting for user input.

These six questions describe the authoring space. Six independent binary choices
would yield 64 declarations. A specialized Rust operation emits only its
reachable cases. A function taking `Vec<Section>` can receive an empty vector,
so emptiness alone supplies no reason to invent a missing-input arm.

## Worked rewrite 1: prefer rendered bytes

**Site.**
[Body selection](../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/FinalBody/Select.rs),
[selected body type](../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/FinalBody.rs)
and
[buffered caller](../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/Buffered.rs).

**Before.** The selector filters the optional compression outcome, tries
serialization and returns original bytes on either unsuccessful path. The caller
inspects the chosen variant for accounting and headers, then consumes it to
obtain the payload.

```text
Body.Select(Render)[Keep, Keep]  -> Original(Bytes) | Transformed(Bytes, Accounting)
Body.Select(Render)[Keep, Stop]  -> Selected | BrokenReplacement(original, reason)
Body.Select(Render)[Stop, Stop]  -> Rendered | Stopped(original, reason)
```

Only the first line describes current behavior. A lowering for that line, inside
the existing selector leaf, is:

```rust
pub(crate) fn Fn(Original:&Bytes, Outcome:Option<CompressOutcome>) -> FinalBody {
	let Candidate = Outcome.filter(CompressOutcome::Compressed);
	match Candidate {
		Some(Rewrite) => match serde_json::to_vec(&Rewrite.Response) {
			Ok(Rendered) => FinalBody::Transformed {
				Bytes:Bytes::from(Rendered),
				Accounting:Rewrite.Accounting(),
			},
			Err(_) => FinalBody::Original(Original.clone()),
		},
		None => FinalBody::Original(Original.clone()),
	}
}
```

The existing combinator chain implements the same policy with one shared
fallback. Keep it when it reads better. A diagnostic `[Keep, Stop]` variant
would retain the serialization error and change the caller's result type. Only
that variant needs the extra branch in its caller.

**Trace.** Supply valid JSON with distinctive whitespace and an outcome that
stored content without replacing it. The original bytes must be delivered
verbatim. A serialization refusal takes the same fallback and contributes no
compression savings. Read accounting through a borrow before consuming
`Payload(self)`. Cache only a cacheable identity with successful upstream status
and payload within the cap. The cache gets a shared handle and the HTTP body
receives the payload handle. Upstream body-read failure occurs earlier and
retains its existing bad-gateway path.

## Worked rewrite 2: turn budgeting, commit and suspension

**Site.** [Turn assembly](../../crates/aphrodite/Source/Context/Flow/Turn.rs),
[budget](../../crates/aphrodite/Source/Context/Flow/Turn/Budget.rs) and
[byte measurement](../../crates/aphrodite/Source/Context/Flow/Section/Size.rs).

**Before.** The budget pass finds the longest legal prefix that fits. Only a
trailing run of optional sections may be dropped. A required section prevents
trimming across it. Each gap contributes one newline byte. Protected overflow is
a valid outcome: the production caller reports the excess, joins the surviving
sections and traces the turn.

**Rewrite.** Give the cut a value before destroying the suffix. This private
calculation can serve both production and an interactive caller:

```rust
struct Cut {
	Keep:usize,
	Bytes:usize,
}

fn Plan(Sections:&[Section], Limit:usize) -> Cut {
	let mut Keep = Sections.len();
	let mut Bytes = JoinedBytes(Sections);
	while Bytes > Limit && Keep > 0 {
		let Last = &Sections[Keep - 1];
		match Last.Protection {
			Protection::Required => break,
			Protection::Optional => {
				Bytes -= Last.Text.len();
				Bytes -= usize::from(Keep > 1);
				Keep -= 1;
			},
		}
	}
	Cut { Keep, Bytes }
}
```

Production can lower directly to the existing result type. Here `JoinedBytes`,
`Section`, `Measured` and `Outcome` are local aliases for existing domain items.

```rust
pub(crate) fn Fn(mut Sections:Vec<Section>, Limit:usize) -> Outcome {
	let Cut = Plan(&Sections, Limit);
	Sections.truncate(Cut.Keep);
	let Floor = Sections.iter().filter(|S| S.Protection == Protection::Required).count();
	let Surviving = Measured { Sections, Bytes:Cut.Bytes, Floor };
	match Cut.Bytes.checked_sub(Limit).filter(|Excess| *Excess > 0) {
		Some(Excess) => Outcome::ProtectedOverflow { Surviving, Limit, Excess },
		None => Outcome::Fits(Surviving),
	}
}
```

This lowers `[missing = impossible, declined = report_and_emit]`, releases
trimmed values and retains vector capacity. Measurement runs once plus one
subtraction per removed suffix item. Preserve the existing measurement/join
agreement check when implementing the rewrite.

**Optional behavior change.** With `declined = Ask`, retain the entire vector,
planned cut, limit and tail in a decision until the caller chooses. The
interactive API can be sketched as:

```text
Fit(Sections, Limit, Next) -> Done(Next(Outcome)) | Waiting(Decision)
Decision.Inspect()         -> borrowed cut, limit and excess
Decision.Accept(self)      -> commit cut, report overflow, run Next once
Decision.Resume(self, n)   -> plan against the retained sections at n, then continue or wait
Decision.Rollback(self)    -> original Vec<Section>, abandon Next
```

For example, the owned decision can carry a native one-use continuation. In this
excerpt `Fit` is the proposed interactive entry point and
`Commit(Cut, Sections)` builds the same `Measured` as the production leaf.

```rust
struct Decision<K> {
	Sections:Vec<Section>,
	Cut:Cut,
	Limit:usize,
	Next:K,
}

impl<K> Decision<K> {
	fn Accept<R>(self) -> R where K:FnOnce(Outcome) -> R {
		let Excess = self.Cut.Bytes - self.Limit;
		let Surviving = Commit(self.Cut, self.Sections);
		(self.Next)(Outcome::ProtectedOverflow { Surviving, Limit:self.Limit, Excess })
	}

	fn Resume<R>(self, Limit:usize) -> Step<R, K> where K:FnOnce(Outcome) -> R {
		Fit(self.Sections, Limit, self.Next)
	}

	fn Rollback(self) -> Vec<Section> { self.Sections }
}
```

Construct `Decision` only for `Cut.Bytes > Limit`. On a fit, call
`Next(Outcome::Fits(Measured))` immediately. On another insufficient limit,
`Resume` produces another decision. The type of `Next` determines what finishing
means at the call site.

Gather the sections once. `Resume` starts at the budget decision. Holding the
source unchanged until commit gives local rollback without cloning every string.
The cost is keeping the dropped candidates alive during the wait. At the
production entry point, joining and tracing still happen exactly once.

**Trace.** Required `alpha`, optional `beta`, optional `cc` total 13 bytes. At
limit 4, production emits `alpha` and reports excess 1. From the interactive
decision, limit 10 keeps `alpha\nbeta`, limit 13 keeps all three, and rollback
returns all original sections. Empty input fits zero. With optional material
before a required section, it survives the floor created by that section.

## Worked rewrite 3: configuration reload and authority to write

**Site.**
[Assess](../../crates/aphrodite/Source/ABI/Configuration/Reload/Assess.rs) and
[apply](../../crates/aphrodite/Source/ABI/Configuration/Reload/Apply.rs).

Read and parse before acquiring the session lock. Lower the decisions to an
assessment, then consume it while updating only the authorized fields.

| Assessment               | Setting           | Stored diagnostic | Reply diagnostic          |
| ------------------------ | ----------------- | ----------------- | ------------------------- |
| Unreadable or empty path | Keep              | Keep              | None                      |
| Omitted or unusable key  | Keep              | Keep              | None                      |
| Invalid TOML             | Keep              | Store a clone     | Return the owned original |
| Ready(boolean)           | Write the Boolean | Keep              | None                      |

```rust
match Assessment {
	Assessment::Ready { Enabled } => {
		State.Configuration.ContextEngineEnabled = Enabled;
		None
	},
	Assessment::Invalid { Diagnostic } => {
		State.Configuration.Error = Some(Diagnostic.clone());
		Some(Diagnostic)
	},
	Assessment::Omitted | Assessment::Unreadable => None,
}
```

This source already has the desired lowering. One invalid assessment has two
owners for its diagnostic and therefore needs one clone. Keep the existing
warning for invalid TOML at the assessment boundary. Write a trace that starts
with a stored error and reloads a valid `false`: the flag becomes false and the
earlier diagnostic survives. That distinguishes this policy from a shared “clear
on success” epilogue.

## Worked rewrite 4: cache lookup and shared allocations

**Site.** [Read](../../crates/aphrodite/Source/Transport/Cache/Get.rs),
[freshness](../../crates/aphrodite/Source/Transport/Cache/Freshness/Classify.rs)
and
[request lookup](../../crates/aphrodite/Source/Transport/Cache/Lookup/Resolve.rs).

```text
Cache.Read     [missing = Miss, expired = EvictThenMiss]
Fresh entry    [recency = Promote, bytes = Share]
Request.Lookup [ineligible = Bypass, absent_after_lookup = CountMiss]
```

Hold the same lock from inspection through promotion or removal. Use the full
cache identity and the caller's single timestamp. Peek without changing recency,
then specialize:

```rust
let Entry = Cache.peek(Identity)?;
match ClassifyFreshness(Entry.StoredAt, Now, Ttl) {
	Freshness::Fresh => Cache.get(Identity).map(|Found| Found.Body.clone()),
	Freshness::Expired => {
		Cache.pop(Identity);
		None
	},
}
```

This excerpt belongs inside the existing lock-acquisition boundary, where
poisoning maps to a miss. An entry at the TTL boundary expires. The public
storage result can be `Option<Bytes>`. The request result needs three variants:
bypass changes no hit/miss counters, miss returns the looked-up identity for
possible insertion, hit returns a rendered response and records the existing
byte, latency and request measurements. Eviction releases the cache's claim. A
response holding another handle still owns its bytes.

## A numeric type can generate a different flow

Pick bit width, signedness and arithmetic policy explicitly. A counter has a
fixed domain or a target-dependent one according to its contract. A stored
counter also specifies whether recovery preserves the value, the original
allocation, or both. For unsigned eight-bit `Add(3)` at 254:

| Policy        | Generated exit                                | Evidence for exact undo                                                                                  |
| ------------- | --------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Wrapping      | Continue with 1                               | Subtract the known delta modulo 256.                                                                     |
| Checked, stop | Stop with original 254 and delta 3            | The stopped value owns both.                                                                             |
| Checked, ask  | Suspend with a choice such as wrap or recover | Preserve operands, a one-use ticket and the remaining program.                                           |
| Saturating    | Continue with 255                             | Inputs 252 through 255 all produce 255. Distinguishing four cases needs two bits or equivalent evidence. |

When lowering fixed-width arithmetic to another backend, preserve the exits as
well as the bits. Rust `u64::checked_add` and a Wasm 64-bit add followed by an
unsigned carry check can implement the same contract. Signed addition needs a
signed overflow check. If widening is offered as a recovery choice, ensure the
remaining program can actually accept the wider result.

## Condense one operation into the next

Give each completed composition a contract small enough for its next caller.
When a batch composes `Advance`, a suspension at item eight owns the completed
prefix, the eighth item's ticket and the remaining suffix. Generate batch
`Resume` from those three fields. Generate whole-batch rollback only with enough
evidence for the completed prefix. When a lower stage stops, let its caller
decide whether delivering a fallback still fulfills the caller's goal.

In the Rust tree, the domain belongs in the path. For example,
`FinalBody/Select.rs` exports `Fn`; `FinalBody.rs` owns the `Enum`. Use the
established public entry point and private local aliases. Avoid multiplying
files into `PreferRenderedBody`, `RequireRenderedBody` and every combination of
policy words. A new named leaf earns its place through a distinct domain
responsibility. A repeated and independently useful composition can be lifted as
one verb. A macro is useful when it eliminates repeated, verified lowering work.
The same semantics can be delivered first in ordinary Rust.

For reference, the
[Strands Rail design](https://github.com/PlayForm/Strands/blob/8d5be4c187c7073d1b1b9d5d1224eb0737ee5b3f/Framework/Design/14-protocol-rail.md)
describes lifting a verified composite back into the vocabulary. If targeting
its pure graph executor, graph descriptions may be shared. Consumable runtime
leases or suspension tickets require single-owner handling in the host or a
graph evaluator that enforces consumption.

## Review a proposed rewrite

- Which previously successful input still succeeds, and with exactly which
  bytes, status, value or allocation identity? Which inputs bypass the operation
  entirely?
- Does any new branch erase an old diagnostic, clone a payload, change cache
  recency, acquire a lock earlier, or run an effect twice?
- For each stop, can the next caller use the remainder? For each suspension, who
  owns the tail, what answers are valid, and what happens on cancellation?
- Is rollback scoped to an actual checkpoint? Could planning before commit
  remove the need for copying or for an undo log?
- Does each public verb correspond to a reachable state? If the generated
  operation simplifies to the original leaf, keep the leaf and reuse the
  description where it clarifies composition.
