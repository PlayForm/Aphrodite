# Hermes middleware - the seam above hooks

When a rewrite must be seen by approvals, must compose with other plugins, or
must change the tool surface the model sees. Verify every call site against the
checked-out `$HOME/.hermes/hermes-agent` before relying on it; paths below are
anchors, not coordinates.

## The four kinds

`hermes_cli/middleware.py` defines exactly four, and `VALID_MIDDLEWARE` is the
accepted set:

| Kind             | Contract                                                                                                                                         | Applied at                                                                                                              |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| `tool_request`   | Rewrite tool args. Returns `{"args": {...}}`; `original_args` preserved; chain composes across plugins; trace entries (`source`/`reason`/`name`) | `apply_tool_request_middleware` -> `tools/calls.py` `handle_function_call`, `agent/tool_executor.py` `_hermes_pipeline` |
| `tool_execution` | Wrap the dispatch: `next_call(payload)` is single-use; may rewrite args, short-circuit, or post-process the result                               | `run_tool_execution_middleware` -> same two call sites                                                                  |
| `llm_request`    | Rewrite the provider payload (`api_kwargs`: messages, **tools**, params, extra_body) before every API call                                       | `agent/turn_api_request.py` `build_request_payload`                                                                     |
| `llm_execution`  | Wrap the provider call itself                                                                                                                    | `agent/turn_api_call.py`                                                                                                |

## Ordering

Agent loop (`agent/tool_executor.py`):

```
relay_tools.execute
  -> tool_request middleware   (original_args = the model's pre-relay args)
  -> tool_execution middleware (wraps the authorized dispatch)
  -> authorization gate / approvals
  -> registry.dispatch
```

Non-loop path (`tools/calls.py`):

```
tool_request middleware
  -> pre_tool_call hooks (block/approve)
  -> ACP edit approval
  -> tool_execution middleware
  -> registry.dispatch -> post_tool_call -> transform_tool_result
```

Consequence: a `tool_request` rewrite is what the approval gate and the repo
self-guards actually see; a `pre_tool_call` `modify` runs later and cannot
reach them.

## Registration

Python-side only: `ctx.register_middleware(kind, callback)`
(`hermes_cli/plugins_context.py`), validated against `VALID_MIDDLEWARE`;
unknown kinds warn but are stored. It is not a `provides_hooks` entry, so a
plugin manifest alone cannot declare middleware - the loader must register it
at import. `register_system_prompt_section(id, content, position=...,
max_chars=...)` is the first-class way to ship bounded advice (frozen per
session) instead of a directives file.

## Choosing the seam

| Need                                                                                    | Seam                                                  |
| --------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| Strip/normalize a command the model wrote (exit-status echo, leading `cd` -> `workdir`) | `tool_request`                                        |
| Run N real executions for one virtual call (chain executor, batch, retry)               | `tool_execution`                                      |
| Change which tools the model sees, or their schemas/descriptions                        | `llm_request` (rewrite `api_kwargs["tools"]`)         |
| Observe only, or veto/approve a call                                                    | hooks (`pre_tool_call`, `post_tool_call`, transforms) |

## Caveats

- **Fail-open.** An exception in request middleware drops the rewrite and the
  call proceeds unmodified; an execution callback that raises before calling
  `next_call` is skipped and the chain continues. The rewrite is never a
  guarantee unless the callback cannot throw.
- **`tool_execution` can bypass authorization.** In the agent path `next_call`
  leads to `_authorized_dispatch`; a callback that returns without calling it
  never reaches the approval gate. Treat that kind as privileged code.
- **Relay runs before middleware** in the agent path, and the non-loop path
  applies Relay intercepts inside `apply_tool_request_middleware`
  (`skip_relay` controls it). Order matters when both rewrite args.
- **Safe-worker policy disables middleware entirely**: `has_middleware`
  returns False and `invoke_middleware` returns `[]` under
  `safe_worker_enabled()`. Ordinary managed workers (kanban) keep it - the
  worker-config bind leaves safe mode False; only the troubleshooting-worker
  bootstrap sets it.
- **Middleware is Python-side.** A Rust dylib is reached from the callback
  through its FFI entry point - one extra hop, no Rust change required for a
  normalizer.
- **No hook kwargs.** Middleware receives `tool_name`/`args` (or `request`) plus
  hook ids and `middleware_trace`; it does not receive the hook's per-call
  result fields.

## Relation to the virtualization dossier

`.hermes/notes/tool-virtualization/` proposes the tool-surface work
(profiles, typed projections, output selector). Its rule - a request
middleware may translate only after validation; do not mutate a command in
execution middleware after approval - is the same split argued above: normalize
in the request phase, execute in the execution phase.
