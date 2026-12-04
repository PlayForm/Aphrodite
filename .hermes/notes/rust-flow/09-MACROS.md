# From selection macros to allocator-backed Rust

The [driver](examples/allocator-flow/main.rs), [macro definitions](examples/allocator-flow/macros.rs),
[body policies](examples/allocator-flow/body.rs) and [storage implementation](examples/allocator-flow/storage.rs)
form a standalone Rust 2024 example targeting Rust 1.100+. The example uses
only the standard library. The snippets below connect each declaration to
the Rust a caller actually sees.

## 1. A macro a second macro can use

```rust
macro_rules! select {
    (source($src:expr) as $held:ident;
     candidate($candidate:expr) as $item:ident;
     apply($attempt:expr);
     missing => $miss:expr;
     declined($err:ident) => $decline:expr;
     ready($out:ident) => $ready:expr $(;)?) => {{
        let $held = $src;
        match $candidate {
            None => $miss,
            Some($item) => match $attempt {
                Err($err) => $decline,
                Ok($out) => $ready,
            },
        }
    }};
}
```

The source and candidate are each evaluated once. The attempted expression
runs only for a present candidate. One handler runs. The invocation supplies
binder names so its handlers can use the values hygienically. The companion
qualifies standard variants through `::core`. This expansion creates no
heap-allocated closure or runtime policy parser.

For a concrete rewrite of [Aphrodite's selector](../../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/FinalBody/Select.rs),
the invocation could read:

```rust
select! {
    source(Original) as Held;
    candidate(Outcome.filter(CompressOutcome::Compressed)) as Rewrite;
    apply(serde_json::to_vec(&Rewrite.Response));
    missing => FinalBody::Original(Held.clone());
    declined(_reason) => FinalBody::Original(Held.clone());
    ready(Rendered) => FinalBody::Transformed {
        Bytes: Bytes::from(Rendered),
        Accounting: Rewrite.Accounting(),
    };
}
```

The combined outcome is still `FinalBody`. The original handle is cloned on
the selected fallback path. The equivalent present behavior needs no error
wrapper. A diagnostic rewrite can return `Err((Held.clone(), reason))` on
decline, forcing the caller to handle serialization refusal.

## 2. Generate all four selection policies

The dependency-free `body_policy!` macro accepts an injected renderer and owns
its fallback bytes. It expands through `select!` on every invocation:

```rust
body_policy!(prefer,          missing = keep, declined = keep);
body_policy!(diagnose,        missing = keep, declined = stop);
body_policy!(require_attempt, missing = stop, declined = keep);
body_policy!(require_render,  missing = stop, declined = stop);
```

The first function returns `Body`. The other three return
`Result<Body, Stopped<E>>`. Only a stop on decline retains a renderer error.
Only a stop on absence constructs `Stopped::Missing`. The three strict
policies share the declared error enum but generate different branches.
Production Aphrodite would keep its bytes handle and accounting type.

## 3. Generate an allocator-parameterized state machine

```rust
counter_flow!(review:   i64, overflow = ask,  undo = entry);
counter_flow!(ask_only: i64, overflow = ask,  undo = discard);
counter_flow!(audit:    u64, overflow = stop, undo = entry);
counter_flow!(strict:   u64, overflow = stop, undo = discard);
```

Each generated module has its own `Step<A>` type. The internal batch loop
also uses `select!`. Missing next delta means the batch is done. A successful
checked addition updates the occupied slot. A declined addition returns
the statically selected exit.

| Policy | Generated overflow variant | Tail | Evidence and commands |
| --- | --- | --- | --- |
| review | Waiting | Owned iterator | Entry word; resume, recover or rollback. |
| ask_only | Waiting | Owned iterator | Unit; resume or recover. |
| audit | Stopped | Dropped | Entry word; recover or rollback. |
| strict | Stopped | Dropped | Unit; recover. |

The essential Rust expansion of the `review` overflow edge looks like this:

```rust
enum Step<A: Allocator> {
    Done(Slot<i64, A>),
    Waiting(Decision<A>),
}

match (*slot.value()).checked_add(delta) {
    Some(next) => *slot.value_mut() = next,
    None => return Step::Waiting(Decision {
        state: Remainder { slot, delta, entry },
        rest,
    }),
}
```

For `strict` the generated arm is `Step::Stopped(remainder)`. The tail is
dropped and the remainder has no rollback method. For `review`,
`resume_wrapping` uses wrapping arithmetic on the failed instruction and
then restores checked arithmetic for the saved suffix. A second overflow
there can produce another decision.

## 4. Bind the declaration to actual storage

```rust
let step = run_in!(review,
    allocator = LayoutLimit(64),
    initial = i64::MAX - 3,
    deltas = vec![2, 2, 1],
);
```

`run_in!` expands to a match on `Slot::try_new_in(initial, allocator)`.
Only the success arm evaluates the deltas expression and invokes the
selected module's `start`. The outer `Result` represents allocation, the
inner `Step` represents arithmetic and continuation. A flag in the driver
makes the lazy evaluation on refusal observable.

The companion's `slot_policy!` separately specializes who keeps the value
and the allocation. See [the allocator implementation and trace](10-ALLOCATOR.md).
Deciding verbs consume their state. The remaining fields on a partially
moved decision, including its iterator, are dropped normally. The macros are
local to the standalone crate. A public macro would also need a deliberate
visibility and input-grammar contract. [Rust macro reference](https://doc.rust-lang.org/reference/macros-by-example.html).

With the four files adjacent and a Rust 1.100+ toolchain, a type check is
`rustc --edition=2024 --emit=metadata main.rs` from the example directory.
