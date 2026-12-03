# Progressive disclosure and full Hermes overloading

Date: 2026-12-03. Status: **research proposal; not active agent instructions**.
Continuation of [tool virtualization](../INDEX.md), independent of the
[benchmark migration](../../bench/rust-harness/INDEX.md). Do not implement as
part of an unrelated source-renaming pass. This dossier records additional
research and candidate experiments; earlier dossiers and examples remain
unchanged.

## Primary objective

No unsolicited raw tool output in the primary model's context when a verified
receipt, handle, deterministic answer, or bounded projection suffices. The
desired unit of model input is decision-relevant information, not execution
output. Execution results remain in the data plane. Discovery is not loading,
loading is not activation, activation is not authorization, and authorization is
not delivery. Every model-issued tool call still receives its required protocol
result. Zero raw output does not mean zero acknowledgement, zero evidence or
silent failure.

## Recommended direction

A stable bootstrap plus a versioned library of doors (capability descriptions,
procedure cards, evidence resources and deterministic recipes), native Hermes
deferred tools, request-scoped instruction activation, typed result delivery,
scoped CCR storage, and optional auxiliary preparation. Start without auxiliary
LLMs. Prefer generic human-reviewable cards and deterministic queries; enable
model-specific rendering or auxiliary selection only where controlled
experiments demonstrate value. Aphrodite overloads the observation and
orchestration surface, not Hermes's security authority or provider protocol.

## Reading order

1. [EVIDENCE.md](EVIDENCE.md): new source inspection and external research.
2. [DOORS.md](DOORS.md): discovery, instruction activation, library contract and
   examples.
3. [DELIVERY.md](DELIVERY.md): zero-unsolicited-raw-output policy and full tool
   coverage.
4. [OVERLOAD.md](OVERLOAD.md): integration, provider adapters and stable prompt
   strategy.
5. [PREPARATION.md](PREPARATION.md): generic library, offline generation and
   auxiliary models.
6. [EXAMPLES.md](EXAMPLES.md): schemas, transcripts and Rust/Python orientation.
7. [VALIDATION.md](VALIDATION.md): incremental gates, experiments and
   acceptance.
8. [library.example.toml](library.example.toml): proposed portable door
   manifests.

Pinned revisions:
[Aphrodite Development aa9c594](https://github.com/PlayForm/Aphrodite/tree/aa9c5944018b5135c2bd22eb144d63cb9d6c62ad),
[Hermes main 6bbc299](https://github.com/NousResearch/hermes-agent/tree/6bbc299e52dc418fdf1b8387546a9b6a693bc078),
[Aphrodite-Hermes bfa900f](https://github.com/PlayForm/Aphrodite-Hermes/tree/bfa900f4792b0be4f18519d3c01319e4fd6073b2).
Aphrodite paths below reflect the newer ARRT tree, not the earlier research
baseline. Hermes has also moved tool_search implementation to tools/deferral.py
(compat shim remains). No source, skill, runtime, release, or benchmark harness
changes. No tests or paid calls.
