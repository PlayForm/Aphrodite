# Evidence - Hermes and Aphrodite integration seams

Status: source inspection, not executed tests. All source links are pinned to
the revisions in [INDEX.md](INDEX.md). Physical Rust paths are migration-input
evidence only.

## 1. Dispatch, hooks, and audience

- [Hermes calls.py:238-289](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/calls.py#L238-L289):
  execution middleware wraps registry dispatch; result transform returns the
  first string or original result. It follows the post-tool observer. A null
  hook response is pass-through, not an empty observation.
- [Inline executors](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/agent/inline_tool_executors.py):
  agent-owned operations do not all traverse registry dispatch. Their
  result-transform seam is separate. Audit all execution paths; a same-name
  override does not necessarily intercept inline tools.
- [Tool executor](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/agent/tool_executor.py):
  persistence, aggregate turn budgets, multimodal conversion, message
  publication, and effect metadata follow execution.
  [Tool round](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/agent/turn_tool_round.py):
  emitted calls require matching results.
- [Local kernel:292-328](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/code_kernel.py#L292-L328)
  and
  [RPC:25-36](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/code_execution_rpc.py#L25-L36)
  both wrap nested tool dispatch with programmatic_file_read().
  [Read tracking:185-236](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/file_tools_read_tracking.py#L185-L236)
  exposes is_programmatic_read(). This is a private but currently usable
  compatibility discriminator for nested execute_code calls, including non-file
  tools.
- [Hook identity tests](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tests/tools/test_code_execution_hook_identity.py)
  verify session, turn, and conversation identity for local and remote nested
  calls. Nested call IDs may still be absent; never infer a unique child ID from
  the parent.
- [Loader:1056-1105](https://github.com/PlayForm/Aphrodite-Hermes/blob/bfa900f4792b0be4f18519d3c01319e4fd6073b2/__init__.py#L1056-L1105)
  forwards JSON kwargs across FFI and registers ordinary tools/hooks. It does
  not currently set audience or register overrides/middleware. Preserve the
  pure-loader design: host capabilities and contextvars are extracted in Python;
  the policy remains Rust-owned. Do not hand-edit generated bindings.

**Risk:** a result transform returning a CCR string inside execute_code can
break a script that indexes a JSON object. A pre-tool rewrite that
auto-backgrounds a programmatic terminal call may also defeat synchronous RPC
expectations. Test both transforms and request rewrites. Missing or unknown
audience must use the conservative native contract, not model elision.

## 2. Terminal capture and verification

[Terminal finalization:220-293](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/terminal_tool_result.py#L220-L293)
invokes transform_terminal_output before ANSI removal, command-sensitive secret
redaction, exit hints, interruption interpretation, and verification evidence.
The hook receives command, output, returncode, task_id, env_type, and
tool_call_id, but not a direct session_id
([hook call:149-162](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/terminal_tool_result.py#L149-L162)).

[Aphrodite terminal bridge](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite-hermes/Source/Hook/Call/Dispatch/Terminal/Fn.rs)
uses last-session fallback where session_id is absent.
[Hook emission](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite/Source/Hook/Emit/Fn.rs)
stores the input string before rendering a reference. Thus early transformation
may store raw secrets, and may remove output needed by Hermes to derive
verification. This is a risk, not a confirmed leak or proof that all redaction
is absent. Audit proxy, logging, live chunks, auto-expand, recursive retrieval,
and exception/debug paths as well.

Proposal: disable aggressive early replacement in the new profile. Prefer the
post-finalization result seam or request-local selection. For full
pre-truncation capture, propose upstream a sanitized observation callback after
semantic verification inputs have been preserved. Do not classify success
exclusively by the generic observer status or stdout string.

## 3. Session identity and durability

- [with_session / with_shared](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite-hermes/Source/Session/With/Fn.rs):
  keyed bounded lock versus session-less last-session fallback. On contention
  the shared compatibility path may execute against a throwaway template. This
  is not a suitable authority for publishing a durable reference.
- [Retrieve handler](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite-hermes/Source/Tool/Registry/Retrieve/Fn.rs):
  hash resolution goes through with_shared; path reads follow a separate
  filesystem route. Test profile/agent/sandbox isolation, including path
  retrieval; a digest is not authorization.
- [Inline Put](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite/Source/State/Store/Put.rs)
  and
  [Evict](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite/Source/State/Store/Evict.rs)
  implement bounded LRU.
  [Get](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite/Source/State/Store/Get.rs)
  reads the map.
  [Resolve One](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite/Source/Resolve/One.rs)
  resolves through that store. Ordinary hook emission cannot by itself promise
  recovery across LRU eviction/restart.
- [Proxy Store](https://github.com/PlayForm/Aphrodite/blob/ab0d45a0f8ac8ddab39728e6019efa9e6eb9ed23/crates/aphrodite/Source/Proxy/Storage/Store/Fn.rs)
  already checks a CcrStore read or successful put before issuing storage
  evidence. Reuse this invariant; prove content identity and retention, not
  merely successful insertion.
- [Hermes result archives](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/results.py)
  preserve oversized/pruned results with session-aware retention and remote path
  mapping. Evaluate as a backing source rather than duplicate persistence.
  Validate archive expiration, deletion, and cross-profile scope.

The earlier [issue 53 plan](../issue-53-per-session-store-plan.md) correctly
identifies the absence of a confirmed proxy session signal. New evidence:
[turn_api_request.py:163-169](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/agent/turn_api_request.py#L163-L169)
passes session_id, task_id, turn_id, api_request_id, platform/model to LLM
request middleware; the same module uses extra_headers for a request-level
header. This is a concrete feasibility lead for local-proxy-only scoped headers,
**not proof** every provider transports them or that the retrieval route is
authorized. Probe actual wire traffic for supported API modes. The proxy must
consume and strip its own header before forwarding upstream; authenticate the
local channel and reject missing/wrong scope in strict mode. Do not expose
identifiers or credentials in model-facing arguments. No fallback to a global
lookup for scoped references.

## 4. Native facilities to preserve

- [File read tracking](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/file_tools.py#L720-L805):
  identical unchanged reads can be stubbed; repeated calls can be blocked.
  Programmatic reads skip the model-facing byte budget and dedup marking. If
  Aphrodite hides a result after native tracking marks it delivered, a
  subsequent native dedup refusal may be wrong from the model's perspective.
- [ContextEngine:110-170](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/agent/context_engine.py#L110-L170):
  compression, deterministic prune, request-local select_context, and
  best-effort turn completion are distinct. Selection occurs before request
  sanitization/cache controls, without mutating durable history; shallow-copy
  references still require care with nested objects.
- [Request assembly](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/agent/turn_request_assembly.py#L142-L185)
  and
  [selection tests](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tests/agent/test_context_engine_select_context.py):
  failure falls open to the assembled request. Never remove half a
  tool-call/result group.
- [Native prune](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/agent/context_compressor_prune.py):
  archives originals first, protects running turn, differentiates warm/cold
  cache, applies reclamation hysteresis.
- [Current Aphrodite engine](https://github.com/PlayForm/Aphrodite-Hermes/blob/bfa900f4792b0be4f18519d3c01319e4fd6073b2/__init__.py#L1138-L1177):
  should_compress is false and compress returns unchanged history. Enabling this
  engine can displace native compaction. Test delegation/fallback before using
  selection in production.
- [Middleware contract](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/website/docs/developer-guide/middleware.md)
  and
  [implementation](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/hermes_cli/middleware.py):
  execution continuation is single-use, fail-open on plugin failure, preserves
  successful downstream result if post-processing raises. Request rewriting
  precedes approval; execution wrapping must not substitute a new unapproved
  command. Fail-open transformation does not mean fail-open authorization.
- [Tool registration](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/hermes_cli/plugins_context.py#L281-L411):
  override is scoped, operator-granted (tools.override capability or legacy
  allow_tool_override). Restore previous entry on unload.
  [Schemas](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/schemas.py#L339-L382)
  defer eligible tools, not core. Registry dispatch alone is not the whole
  guardrail pipeline.
- [Tool-search catalog](https://github.com/NousResearch/hermes-agent/blob/8c2837ef0957ebf99f6b60aca50619121e3384ee/tools/tool_search_catalog.py):
  grouped budgeted listing and lexical ranking already exist; do not rebuild
  tool discovery unnecessarily.

## 5. Comparative research

- [Anthropic advanced tool use](https://www.anthropic.com/research/advanced-tool-use):
  programmatic calls and deferred schema discovery are complementary. Reported
  improvements are workload-specific, not predictions for Aphrodite.
- [Cloudflare Code Mode](https://blog.cloudflare.com/code-mode-mcp/)
  (2026-02-20): search and execute expose a large API with a small initial
  schema.
  [MCP integration documentation](https://developers.cloudflare.com/agents/tools/codemode/mcp/)
  describes approvals and execution continuation.
- [The Complexity Trap](https://arxiv.org/abs/2508.21433): simple historical
  observation masking competes with model summarization on SWE-agent; compare
  deterministic masking before adding a secondary model.
- [MCP tool spec](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/server/tools.mdx):
  structuredContent can coexist with text for compatibility; select one faithful
  representation for the model, preserve typed data for code. Resource links
  require access control.

No external claim is an Aphrodite benchmark. Recheck upstream compatibility at
implementation time.
