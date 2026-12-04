# Transport: attach effects to the event they describe

Trace the request classifier, selected leaf and outward response together.
Cache lookup, a buffered response and an event stream have different
completion points. A rewrite can preserve bytes while changing every timing
or cache measurement.

## Cache lookup has two result types

[Storage lookup](../../../crates/aphrodite/Source/Transport/Cache/Get.rs) returns
`Option<Bytes>`. [Request lookup](../../../crates/aphrodite/Source/Transport/Cache/Lookup/Resolve.rs)
returns bypass, miss with full identity, or a rendered hit. The
[identity](../../../crates/aphrodite/Source/Transport/Cache/Identity.rs) uses
canonical request bytes for equality. A digest collision cannot authorize
replaying another request's response.

| Route and state | Storage action | Caller effect |
| --- | --- | --- |
| Ineligible | No lookup | No hit or miss increment. |
| Eligible, absent | Observe miss | Increment misses and carry the looked-up identity. |
| Eligible, expired | Peek, remove entry, miss | Same request-level miss; cache relinquishes its entry. |
| Eligible, fresh | Peek, promote with get, share bytes | Hit, record avoided encoded bytes, request and latency; render a response. |

Hold the same lock from inspection through removal or promotion. Poisoned
acquisition currently maps to an absent value at the storage boundary.
Pass a single timestamp to the [classifier](../../../crates/aphrodite/Source/Transport/Cache/Freshness/Classify.rs).
At TTL equality the entry expires. A timestamp later than the observation
time contributes zero elapsed time; for positive TTL that entry is fresh.
Preserve the distinction between avoided encoded bytes on a hit and content
savings attributed to compression.

## Buffered path: the selected variant grants accounting rights

The [selector](../../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/FinalBody/Select.rs)
and [caller](../../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/Buffered.rs)
can be described by a short sequence:

```text
Select(Render)[Keep, Keep]  -> Original | Transformed
Borrow selection             -> prepare headers and applicable accounting
Consume selection            -> own payload
Eligible cache entry         -> retain a shared handle
Construct response           -> move the remaining handle
```

An upstream body-read failure occurs before fallback bytes exist. It records
the detail server-side and returns bad gateway. Once there is a complete
body, a missing replacement or render failure selects the exact original.
An insertion requires a cacheable identity, successful upstream status and
a selected payload within the cap. A cache entry and in-flight response can
own the same heap-backed payload. Eviction spends the cache's claim.

## Streamed path: effects occur when items are polled

The [SSE response](../../../crates/aphrodite/Source/Transport/Handle/Proxy/Respond/Stream.rs)
returns before body exhaustion. The body then owns the upstream stream. A
lowering that observes each item can preserve lazy delivery:

```rust
let State = Context.State.clone();
let Observed = Response.bytes_stream().inspect(move |Item| {
    match Item {
        Ok(Bytes) => { State.ResponseBytes.fetch_add(Bytes.len() as u64, Ordering::Relaxed); }
        Err(_) => { State.StreamErrors.fetch_add(1, Ordering::Relaxed); }
    }
});
let Body = Body::from_stream(Observed);
```

The handler records time to headers and request history, copies the
appropriate headers and marks the response streamed. An observed sequence
of four successful bytes, seven successful bytes and an error contributes
eleven body bytes and one stream error. The error stays visible downstream.
Dropping the body before a further item is polled leaves that item's counters
untouched. Collecting first changes memory growth, latency and cancellation.
Substituting an empty chunk on error changes the wire contract. Consult the
[stream cases](../../../crates/aphrodite/Source/Transport/Test/Stream.rs) and
[cache cases](../../../crates/aphrodite/Source/Transport/Test/Cache.rs) when
identifying the observable difference a patch must preserve.
