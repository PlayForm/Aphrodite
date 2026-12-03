# Hermes host integration - Python sketches

Illustrative integration pseudocode. Host APIs are version-sensitive. Do not paste these
into the current loader; first revalidate against actual Hermes and current ARRT layout.
Keep generated bindings generated and loader/template parity intact.

## 1. Audience detection

Observed private compatibility seam:
[local kernel](https://github.com/NousResearch/hermes-agent/blob/30d00825fb4253b34fb568e036f3a33988a9bc9e/tools/code_kernel.py#L292-L328),
[read tracking](https://github.com/NousResearch/hermes-agent/blob/30d00825fb4253b34fb568e036f3a33988a9bc9e/tools/file_tools_read_tracking.py#L185-L236).

```python
def consumer_from_host():
    try:
        from tools.file_tools_read_tracking import is_programmatic_read
    except ImportError:
        return "unknown"
    try:
        return "program" if is_programmatic_read() else "model_candidate"
    except Exception:
        return "unknown"

def transform_tool_result(**kw):
    if consumer_from_host() != "model_candidate":
        return None  # native result; NOT empty string
    if not verified_model_facing_path(kw):
        return None  # host adapter must establish this, not assume all non-program calls
    if not trusted_scope_available(kw):
        return None
    if not isinstance(kw.get("result"), str):
        return None  # multimodal/other shapes unchanged
    # Implementation-specific FFI adapter, policy lives in Rust.
    return rust_delivery_or_none(kw)
```

The three helper functions are proposed host adapters, not public Hermes functions.
is_programmatic_read false alone does not establish model audience on every path.
Unknown identity/audience fails open for delivery, never for authorization.
Apply the same conservative guard to pre_tool_call transformations (auto-background,
chain splitting) and early terminal output. Avoid using task_id as sole authority.

## 2. Terminal capture boundary

Current foreground finalizer calls early transform before output redaction and verification.
Therefore do not publish raw early output or store it just to make a shadow benchmark.

```python
def transform_terminal_output(**kw):
    # Native finalizer still needs output for redaction, hints and evidence.
    return None

def transform_tool_result(**kw):
    # After native result finalization; still audit every tool's redaction contract.
    return policy_at_verified_boundary(kw)
```

A future upstream event could expose sanitized full capture before truncation, plus
trusted verification/effect metadata, without replacing the input to verification.
Do not call an upstream hook name that does not exist. See dossier EVIDENCE.

## 3. Delivery-only request metadata

If introducing view, consume it in tool_request middleware before native guardrails;
maintain per-call metadata keyed by trusted session+turn+call. This is pseudocode:
registration and storage must be scoped and thread-safe.

```python
def tool_request(tool_name, args, **host):
    if tool_name not in supported_views or "view" not in args:
        return None
    scope = trusted_call_identity(host)
    if scope is None:
        return None  # do not advertise extension if identity cannot be propagated
    effective = dict(args)
    view = effective.pop("view")
    validate_view(tool_name, view)  # rejects unsupported view
    remember_delivery_preference(scope, view)
    return {"args": effective, "source": "aphrodite", "reason": "delivery preference"}

def tool_execution(tool_name, args, next_call, **host):
    result = next_call(args)  # once, exact approved effective args
    # Optional observation of already-authorized result; no rerun on exception.
    try:
        note_native_outcome(host, tool_name, result)
    except Exception:
        pass
    return result
```

Do not return modified execution args after approval. Avoid same-name recursive dispatch.
Host may fail open if middleware raises before execution; invalid new arguments need
an explicit validation path, not a swallowed exception. Do not enable view schemas until
the full dispatch path is tested, including provider strict-mode materialization.
No new hook should treat model-supplied session_id as authority.

## 4. Scoped proxy header feasibility

Observed [request middleware call](https://github.com/NousResearch/hermes-agent/blob/30d00825fb4253b34fb568e036f3a33988a9bc9e/agent/turn_api_request.py#L163-L173)
includes session_id, turn_id, api_request_id, platform, model, provider, base_url, api_mode.
This is a candidate seam, not an implemented security protocol.

```python
def llm_request(request, **host):
    if not exact_configured_local_proxy(host.get("base_url")):
        return None
    identity = trusted_session_identity(host)
    if identity is None:
        return None
    updated = dict(request)
    headers = dict(updated.get("extra_headers") or {})
    # Short-lived authenticated capability issued by the local runtime, not the LLM.
    headers["X-Aphrodite-Scope"] = issue_local_scope_capability(identity)
    updated["extra_headers"] = headers
    return {"request": updated, "source": "aphrodite", "reason": "local scope"}
```

Exact destination match, no redirects forwarding the header, no model exposure, no logs,
strip header before upstream forwarding, reject missing/invalid capability on scoped
retrieval. Functions above are conceptual. Probe provider modes and HTTP transports;
middleware context existing does not prove header support. No general outbound header
injection. Legacy global store must not be a fallback for scoped references.

## 5. Registration and overrides

Use ctx.register_hook for observation, register_middleware for supported host contracts,
register_tool only for actual tools. Same-name overrides need operator grant and lifecycle
tests. Preserve original tool metadata/availability and dynamic schema variants.
Do not call ctx.dispatch_tool as if it were the full authorization pipeline.

```python
def register(ctx):
    ctx.register_hook("transform_tool_result", transform_tool_result)
    # When capability negotiated and adapter complete:
    # ctx.register_middleware("tool_request", tool_request)
    # ctx.register_middleware("tool_execution", tool_execution)
    # ctx.register_middleware("llm_request", llm_request)
```

No hooks should be registered by this example file. Keep default behavior unchanged.
Feature detect supported host versions, including absent middleware and context selector.
Existing loader forwards JSON to Rust; extract only serializable trusted metadata,
never stringify arbitrary provider clients or credential-bearing kwargs.
