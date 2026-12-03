//! Applying the decisions to the registry.
//!
//! Run the retention pass over the registry.
//!
//! The thresholds live in `Expire::Decide`; this leaf only wires them to the
//! registry's one mutation that both filters and reports.

use crate::Runtime::Poll::{
	Expire::{Decide::Fn as Decide, Report::Struct as Expiry},
	Registry::{Retain::Fn as Retain, Struct as Registry},
	Task::Struct as Record,
};

/// Apply one decision per task at `Turn`.
pub(crate) fn Fn(This:&mut Registry, Turn:usize) -> Expiry { Retain(This, |Task:&mut Record| Decide(Task, Turn)) }
