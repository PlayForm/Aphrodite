//! The public pair shape, projected from the plan.

use crate::{
	Runtime::Poll::Should::Plan::Struct as Background,
	Session::Identity::Command::Struct as Command,
};

/// The public pair shape, projected from the plan.
///
/// A tuple rather than the plan itself because this is the crate's public surface for
/// the bridge, and the plan's label is the only field it reads. The identity half stays
/// typed, so a caller cannot substitute a different kind of identity for it.
pub(super) fn Fn(Plan:Background) -> (Command, String) { (Plan.Identity, Plan.Label) }
