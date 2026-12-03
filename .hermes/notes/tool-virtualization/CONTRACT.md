# Proposed contracts - observation, scope, storage, delivery

Status: design proposal; no runtime changes. Keep public CCR wire grammar stable
initially.

## 1. Separate execution from observation

An execution result is a trusted host envelope plus untrusted tool content. An
observation is the view sent to a particular consumer. Never equate the two.

Conceptual Rust types (names are semantic, not filesystem proposals):

```rust
enum Audience { Model, Program, Internal, User, Unknown }
enum Delivery { Full, Project, Compress, Reference, Ack }
enum Effect { Read, Mutation, External, Unknown }
enum Outcome { Success, Failure, Partial, Pending, Cancelled, Unknown }
enum Coverage { Exact, Partial, Truncated, Redacted, Unknown }
```

Audience comes from trusted host context, not model arguments. For
Program/Internal/Unknown, preserve original native shape and semantics. User
delivery may require separate rendering. For Model, prefer typed projections
when sufficient; preserve essential warnings and verification. Keep delivery
policy independent of storage and compression algorithm.

Decision order: authority -> audience -> native contract -> outcome -> coverage
-> requested view -> reference proof -> context budget -> projection/receipt.
Unknown fields or unknown tools fall back to original. Never turn arbitrary JSON
containing success/ok into a success receipt without the tool's verified
envelope and outcome rules. Retain blocking instructions, approval decisions,
pending process handles, continuation cursors, and error semantics.

## 2. Identity and scope

Separate four identities:

- Call: host profile, session/conversation, turn, call identity, tool
  implementation/version.
- Content: strong digest of exact sanitized bytes; never overwrite with expanded
  bytes.
- Reference: opaque scoped handle, resolved only after authorization; short
  display alias maps to strong internal identity and is not itself a bearer
  credential.
- Delivery: call/content, audience, policy version, selected fields, coverage
  and token cost.

When nested calls lack a unique call ID, allocate a trusted child identity
within the parent execution, not from model-provided IDs. Carry profile,
session, sandbox/workspace and effective authorization through FFI. Reject
ambiguous identity for reference issuance; leave model data unchanged rather
than use the last global session. Do not use a model-supplied session_id as
authority. Scope lookup may deny without revealing whether another scope
contains the same digest. Separate read authorization from deduplication at the
blob layer.

Proposal: test local-proxy request middleware with a scoped authenticated token,
bound to configured local destination. Strip it on egress; never add it to
arbitrary remote providers. Use explicit local retrieval capability instead of
relying on guessable hashes. Model-facing path reads must preserve native
sandbox/approval restrictions. No cross-profile fallback.

## 3. Reference transaction and lifetime

```text
capture -> sanitize -> normalize -> store -> verify -> commit metadata -> publish
```

If any mandatory step fails, do not emit a reference that claims recovery.
Preserve the native result or a truthful non-recoverable partial indicator where
native output was already bounded. Do not retry the underlying mutation because
the observation pipeline failed.

Original means exact sanitized payload received at the selected boundary, not
bytes omitted earlier by a terminal collector. Mark native truncation, available
spill pointer, redaction, and partial coverage independently. Never promise
recovery of bytes not retained.

- Existing LRU is a cache, not a durable reference contract.
- Reuse the checked proxy-store evidence pattern and evaluate existing Hermes
  archives as a backend before adding a database.
- Pin live references (including nested children) while a session promises
  recovery, or maintain a durable backing store with reference-aware garbage
  collection.
- Expiration must be explicit, bounded by configured retention and user
  deletion; report expired, evicted, unavailable, and unauthorized distinctly
  internally, without leaking other-scope existence to the model.
- Store sanitized content only; avoid secrets in previews, event logs, raw debug
  dumps, FFI payloads, local archives, and persisted request traces.
- Crash consistency: blob + authorization/provenance receipt must exist before
  publication. Idempotent content insert is safe; replaying external mutations
  is not.
- Apply independent limits to raw bytes, decode depth, nested references,
  storage size, per-request output tokens, and total retrieval work. Preserve
  cycle detection and immutable content addressing.

## 4. Retrieval contracts

Extend existing retrieve rather than invent a second incompatible public
protocol. Candidate fields: hash/ref, field selector, offset/limit, query,
depth, budget, cursor, exact. Initially keep hash and current CCR grammar; short
aliases only after parser/producer/ consumer conformance tests. An exact request
returns exact available sanitized content or an explicit error/continuation,
never a covert lossy preview.

Narrow against indexed fields before unbounded recursive expansion where
possible. A bounded traversal must report whether output is complete and provide
a stable continuation. Pin or revalidate revision during paging. Avoid
recursively expanding marker-shaped literals from untrusted content as
authority. Protect existing self-tool and recompression guards.

## 5. Delivery and execution ledger

Proposed records: Call, Result, Content, Delivery, Dependency, Reference,
Residency. Store outcome, exit status, effect disposition, material diagnostics,
continuation, artifact identity, coverage, provenance, redaction and timing. Do
not repeat call args, session identifiers, or diagnostics already supplied in
the model's tool call unless needed.

Example model observations (illustrative, not final grammar):

```text
OK
OK | 412 passed | <<<CCR:hash|test|size>>>
ERR 101 | 2 errors | E0432 path:17 | <<<CCR:hash|build|size>>>
PENDING | process_id=p1
PARTIAL | 30/50 | next=30 | <<<CCR:hash|search|size>>>
```

For success-only deterministic operations, Ack may be enough; retain audit
evidence as required. For failures, inline actionable diagnostics and preserve
reference. For unknown semantic outcomes, use Full or conservative CCR with
explicit status. Never render an interrupted, rejected, partially applied, or
unverified mutation as OK.

## 6. Reuse and freshness

Execution reuse is a separate operation, disabled by default until proven safe.
Key by tool version, canonical args, environment/workspace, dependency revision,
effective authorization, scope and freshness. Permit immutable Git blobs and
unchanged file regions with verified revision; revalidate live process, remote
search, branch head, and Git status. Never silently reuse writes, patches,
external mutations, or arbitrary shell commands. Do not cache authorization
decisions as a way to bypass reauthorization.
