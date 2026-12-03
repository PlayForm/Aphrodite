//! Select a terminal plan.

pub mod AfterSplit;
pub mod Empty;
pub mod Split;

use crate::Hook::Terminal::{
	Input::Struct as Input,
	Plan::Enum as Plan,
	Policy::Struct as Policy,
	Select::{AfterSplit::Fn as AfterSplit, Empty::Fn as Empty, Split::Fn as Split},
};

/// Choose the plan from the policy and the input, in the contract's order.
///
/// The order is the contract, not an implementation detail: empty → the
/// auto-expand decision → the chain-split attempt → the unmarked-output
/// threshold → the live-container decision → ordinary compression. Reordering
/// any two changes what the model reads, which is why the sequence is spelled
/// out here as three named steps in that order rather than as a flat table.
///
/// Pure: no `&mut AphroditeState`, no store, no marker. Everything the plan
/// carries was derived from the content and the snapshotted policy - including
/// the input itself, which moves into the plan so the executor cannot be handed
/// a different one.
pub(crate) fn Fn<'a>(Policy:&Policy, Input:Input<'a>) -> Plan<'a> {
	Empty(Input.Content)
		.or_else(|| Split(Policy, Input))
		.unwrap_or_else(|| AfterSplit(Policy, Input))
}
