//! Rewriting the tool output inside a Chat Completions response.
//!
//! `Plan` decides, `Apply` writes, `Fn` is the two together. Nothing here
//! injects the `AphroditeRetrieve` tool definition into `tool_calls` - that was
//! tried and reverted (Bug 18) because it makes the upstream see a tool it never
//! advertised; the Python plugin registers the tool instead.
//!
//! Compress the tool output inside a Chat Completions response.
//!
//! Plan, then apply, then hand back the outcome: the response body and what each
//! choice became travel together, so the responder can decide the headers, the
//! counters and the accounting from the same pass that produced the bytes.
//!
//! `None` means nothing was attempted - the body is not a completion envelope,
//! or no store is configured. A body that was examined and left alone comes back
//! as `Some` with every summary `Unchanged`, which is a different fact and is
//! what `Outcome::Compressed` distinguishes.

pub mod Apply;
pub mod Outcome;
pub mod Plan;
pub mod Rewrite;
pub mod Sizing;

use crate::Transport::Log::Dev::Fn as DevLog;
use crate::Transport::Request::Context::Struct as RequestContext;
use crate::Transport::Compress::Chat::{
	Apply::Fn as ApplyRewrites,
	Outcome::Struct as CompressOutcome,
	Outcome::Summary::Enum as RewriteSummary,
	Plan::Fn as PlanRewrites,
};

/// Rewrite the completion's oversized tool output.
pub(crate) async fn Fn(
	Context:&RequestContext<'_>,
	ResponseBody:&[u8],
	HeadroomBudget:Option<&str>,
) -> Option<CompressOutcome> {
	let mut Response:serde_json::Value = serde_json::from_slice(ResponseBody).ok()?;
	// The choices array is taken once and handed to both stages - the plan reads
	// it, the apply writes it - so neither has to re-derive where it lives, and the
	// plan cannot mutate what it is deciding about.
	let Choices = Response.get_mut("choices")?.as_array_mut()?;
	let Rewrites = PlanRewrites(Context, Choices.as_slice(), HeadroomBudget).await?;
	let Summaries = ApplyRewrites(Choices.as_mut_slice(), Rewrites);

	let Outcome = CompressOutcome { Response, Summaries };

	DevLog(Context.State.Dev, || {
		let Summary = Outcome
			.Summaries
			.iter()
			.map(RewriteSummary::Summary)
			.collect::<Vec<_>>()
			.join(",");

		tracing::info!(ID = %Context.ID, Rewrites = %Summary, "<<< REWRITE")
	});

	// `None` when nothing was stored at all: a below-threshold body, a disabled
	// store, or a failed write. `Some` covers both a marker replacement and an
	// inline store, because the two differ on the wire - which
	// `Outcome::Compressed` answers - and the caller needs to see both.
	Outcome.Rewritten().then_some(Outcome)
}
