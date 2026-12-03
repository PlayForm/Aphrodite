//! Select a tool-result plan.

use crate::{
	Content::{Prepared::Prepare::Fn as PrepareChain, Segment::Marker::Const as Marker},
	Hook::{
		Reason::Enum as Reason,
		Tool::Const as Essential,
		ToolResult::{Input::Struct as Input, Plan::Enum as Plan, Policy::Struct as Policy},
	},
};

/// Choose the plan from the policy and the input, in the contract's order.
///
/// The order is the contract, not an implementation detail: empty → essential
/// tool → Aphrodite's own tools → the chain split → the unmarked threshold → the
/// live container → ordinary compression. The first three gates are one ordered
/// table of pure predicates, so the precedence is visible as data; the split is
/// a statement because it carries a PREPARED batch, and a batch that failed to
/// prepare is not a plan. Everything after it is a gate again.
///
/// The chain-split gate sits BEFORE the threshold gate for the reason the
/// terminal path documents: below-threshold marked output would otherwise pass
/// through with the segment markers still in it, and the model would read
/// `__APHRODITE_SEG__` as if it were output. Preparation is pure, so a failed
/// split simply falls through to the gates that follow.
///
/// The auto-expand gate is a POLICY, not a gate: it does not choose a plan, it
/// removes the threshold, split and live-container paths, so that under
/// auto-expand the content reaches the compress path (which returns it inline)
/// and no marker can leak.
///
/// Every plan built here carries the input it will execute, so the executor is
/// never handed an input of its own choosing. `Input` is moved exactly once, on
/// the single path that reaches it.
pub(crate) fn Fn<'a>(Policy:&Policy, Input:Input<'a>) -> Plan<'a> {
	let Content = Input.Content;
	let Tool = Input.Tool;
	let Unmarked = !Policy.AutoExpand;
	let Bypass = Essential.contains(&Tool);
	let Own = Tool.starts_with("aphrodite_") || Tool.starts_with("headroom");
	let BelowThreshold = Unmarked && Policy.Threshold > 0 && Content.len() < Policy.Threshold;
	let Live = Policy.Live && Unmarked;

	let Passthrough = [
		(Content.is_empty(), Reason::Empty),
		(Bypass, Reason::EssentialTool),
		(Own, Reason::SelfTool),
	]
	.into_iter()
	.find(|(Hit, _)| *Hit)
	.map(|(_, Reason)| Reason);

	if let Some(Reason) = Passthrough {
		return Plan::Passthrough(Reason);
	}
	if Unmarked && Policy.ChainSplit && Content.contains(Marker) {
		match PrepareChain(Content) {
			Some(Prepared) => return Plan::Split(Prepared),
			None => {},
		}
	}
	if BelowThreshold {
		return Plan::Passthrough(Reason::BelowThreshold);
	}
	if Live {
		return Plan::Live { Input };
	}
	Plan::Compress { Input, AutoExpand:Policy.AutoExpand }
}
