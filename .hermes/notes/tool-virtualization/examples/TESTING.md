# Example validation and integration plan

All files in this directory are orientation examples. No live tool invocation is
needed for the offline checks. The toy model is not a production compressor,
persistent store, authorization layer or Hermes integration.

Run from repository root after checkout:

```sh
python3 .hermes/notes/tool-virtualization/examples/validate_examples.py
python3 -m unittest discover -s .hermes/notes/tool-virtualization/examples -p 'test_*.py'
```

The schema validator implements a small subset of JSON Schema (types, enum,
pattern, array, bounds, required, additionalProperties, anyOf) plus relational
cross-field checks. It is not a provider conformance validator. It verifies
example arguments rather than inventing live results.

## Expected offline fixture coverage

- 16 positive calls across native, Native+, relational and Code Mode.
- 8 invalid calls including conditional host requirements and model-supplied
  scope.
- 39 before/after synthetic result fixtures, including failure, partial,
  pending, programmatic, unknown audience, native dedup, multimodal and storage
  failure.
- Toy policy tests: program/unknown pass-through, no success-only elision for
  requested data, error preservation, warning preservation, no reference on
  failed storage, same-digest cross-scope denial, immutable sanitized bytes and
  explicit deletion.

Example result schemas are illustrative; not captured native wire. Before
implementing, add real captured fixtures for tool/version/provider. Every
fixture should record source revision, original/effective args, native result,
intended audience, policy version, delivery, coverage, expected outcome and
reference retention. Use synthetic secrets only.

## Integration test outline

```python
def test_programmatic_result_preserved(host):
    # Pseudocode: fixture host with a real plugin and persistent kernel.
    result = host.execute_code(
        "from hermes_tools import read_file\n"
        "r=read_file(path='fixture.rs')\n"
        "assert isinstance(r['content'], str)\n"
        "print('PASS')"
    )
    assert result.native_stdout_contains("PASS")
```

```python
def test_mutation_not_replayed(host):
    # Pseudocode: inject observation-layer failure after native mutation.
    host.inject_transform_failure()
    host.call_authorized_mutation_once()
    assert host.native_mutation_count == 1
    assert host.native_outcome_preserved()
```

Add equivalent local/remote/per-call kernel, direct/inline tool, two concurrent
scopes, profile reset, cache warm/cold, native spill, redaction, override
unload, approval failure, provider pairing and context-engine fallback tests.
See [VALIDATION.md](../VALIDATION.md) for release gates. No default-on rollout
without live paired task success and net cost.

## Benchmarking before/after

Count actual tool executions separately from model inference calls. Include tool
schema, system prompt, tool result, retrieval, cache hits/writes,
output/reasoning, retries and failed task cost. Compare native, current
Aphrodite, result-only Native+, selection, fusion and minimal-schema profiles
independently. Do not claim token reductions from these small examples; run the
existing conversational benchmark harness on clean paired workspaces. Report
uncertainty and failures.
