# Rust semantic contract sketches

These are type-level orientation sketches, not compiled production Rust or a proposed
physical file tree. After the renaming pass, resolve each semantic relation through the
canonical ARRT taxonomy; use one independent definition per semantic file, kind-named
exports and operation-before-subject conventions from the active skills.

## 1. Separate authority, effect, result and view

```rust
enum Audience { Model, Program, Internal, User, Unknown }
enum Outcome { Success, Failure, Partial, Pending, Cancelled, Unknown }
enum Effect { Read, Mutation, External, Unknown }
enum Coverage { Exact, Partial, Truncated, Redacted, Unknown }
enum View { Auto, Full, Diff, Reference, Ack }
enum Delivery { Full, Project, Compress, Reference, Ack }

struct Scope {
    profile: ProfileId,
    session: SessionId,
    sandbox: SandboxId,
}

struct Observation<'a> {
    native: &'a str,          // exact sanitized native envelope at chosen boundary
    audience: Audience,      // trusted host fact
    outcome: Outcome,        // tool-specific normalization
    effect: Effect,
    coverage: Coverage,
    view: View,
    scope: Option<&'a Scope>,
}

enum Plan<'a> {
    Passthrough(&'a str),
    Project(Projection<'a>),
    Receipt(VerifiedReceipt),
    Reference(ReferencePlan<'a>),
}
```

Identifiers, Projection and ReferencePlan are placeholders for semantic owners, not
existing types. In production borrow data where possible; avoid JSON parse/serialize
and large clones on pass-through.

## 2. Pure policy selection

```rust
fn select<'a>(o: &'a Observation<'a>, facts: &Facts) -> Plan<'a> {
    if !matches!(o.audience, Audience::Model) || o.scope.is_none() {
        return Plan::Passthrough(o.native);
    }
    if matches!(o.view, View::Full) || !facts.native_contract_known {
        return Plan::Passthrough(o.native);
    }
    if !matches!(o.outcome, Outcome::Success)
        || !matches!(o.coverage, Coverage::Exact)
        || facts.material_warning
        || facts.pending_or_approval
        || facts.output_is_requested_data
    {
        return Plan::Passthrough(o.native);
    }
    if facts.verified_receipt_is_sufficient {
        return Plan::Receipt(facts.receipt());
    }
    if facts.projection_is_sufficient {
        return Plan::Project(facts.projection());
    }
    Plan::Passthrough(o.native)
}
```

Initial conservative gate; extend actionable failure + reference only after typed
normalizers and durability gates. A receipt must not imply unverified task success.
A pure select function does not mutate State or write storage. Separate Plan from Apply
and preserve existing Hook tool/terminal policy contracts rather than duplicate.

## 3. Recoverable reference issuance

```rust
struct StoreEvidence {
    content: Digest,
    scope: ScopeId,
    retention: RetentionProof,
}

fn publish(
    store: &dyn ScopedStore,
    input: &SanitizedContent,
    scope: &Scope,
) -> Result<Reference, PublishError> {
    let digest = digest_exact_bytes(input.as_bytes());
    let proof = store.put_verified(scope, digest, input)?;
    // Bind scope, digest, coverage, provenance and retention before exposure.
    let reference = store.commit_reference(scope, proof)?;
    Ok(reference)
}
```

If any stage fails, keep native result. Do not rerun underlying tool. StoreEvidence must
be capability-bound and not constructible from arbitrary model JSON. Content hash is not
authorization. Existing proxy checked store is a starting point, existing inline LRU is
not a lifetime guarantee. Handle live child references and retention graph atomically.

## 4. Typed terminal normalization

```rust
struct TerminalResult<'a> {
    exit: Option<i64>,
    output: &'a str,
    error: Option<&'a str>,
    pending: bool,
    verification: Option<Verification>,
    continuation: Option<Spill>,
    warnings: Vec<Diagnostic<'a>>,
}

fn classify(result: &TerminalResult<'_>, command: &CommandFacts) -> Outcome {
    if result.pending { return Outcome::Pending; }
    if command.interrupted { return Outcome::Cancelled; }
    if result.error.is_some() { return Outcome::Unknown; }
    match (command.kind, result.exit) {
        (CommandKind::Grep, Some(1)) => Outcome::Success, // no match
        (_, Some(0)) => Outcome::Success,
        (_, Some(_)) => Outcome::Failure,
        (_, None) => Outcome::Unknown,
    }
}
```

CommandFacts and CommandKind come from verified parsing, not arbitrary substring match.
No generic "ok": true inference. Distinguish no-match from successful requested match.
Preserve existing native exit meanings, pipeline status, warnings, interruption markers,
verification evidence, spill and cwd. Unknown command is Full even on exit 0.

## 5. Ledger relationship model

```text
Scope 1 ---- N Call
Call  1 ---- N Result
Result N --- 1 Content
Result 1 --- N Delivery
Reference N - 1 Content
Reference N - 1 Scope
Delivery 1 - N Residency
Call N ----- N Dependency
```

Content stores exact sanitized bytes and digest. Call records original/effective args
(subject to redaction), implementation version and identity. Result records native
outcome/effect/coverage. Delivery records audience, selected representation and token
estimate. Reference binds authority and lifetime. Residency belongs to request/cache
generation. Dependency records resource/revision or prior result. Do not store duplicate
bodies in every relation. Use existing state domains and CCR backend when feasible.

## 6. Semantic naming orientation

Candidate relations (not paths): Audience, Coverage, Outcome, Effect, Delivery, Plan,
Projection, Receipt, Scope, StoreEvidence, Reference, Residency, Dependency, ReuseKey,
Resolve, Validate, Select, Apply, Render. Resolve actual declaration placement after
migration. Never introduce named exports duplicating the full directory path or force a
new hierarchy while ARRT is being migrated.
