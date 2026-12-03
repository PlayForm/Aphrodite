//! The poll-worker auto-backgrounding domain's share of the session state.
//!
//! - `Struct` - the background-task deque and the master switch.
//! - `Default.rs` - the seed (no tasks, auto-backgrounding on).
//!
//! The poll-worker auto-backgrounding domain's own fields.
//!
//! Split out of `State::Struct` so the poll-worker registry, insert, expire and
//! status paths take `&mut PollWorker::Struct` or `&PollWorker::Struct`: the
//! background-task deque and the master switch are one domain, and the expiry
//! sweep needs nothing else the session carries.

pub mod Default;

use std::collections::VecDeque;

use crate::Runtime::Poll::Task::Struct as Task;

/// The background-task deque and the master on/off switch that fills it.
#[derive(Clone)]
pub struct Struct {
	/// Background tasks created by the poll-worker auto-backgrounding
	/// heuristic (cap 4, evict oldest completed/stale on overflow).
	pub Tasks:VecDeque<Task>,
	/// Master on/off for poll-worker auto-backgrounding. When false,
	/// no tool output is auto-backgrounded (existing bg_tasks still
	/// receive lifecycle nudges and expiry). Default true. Env:
	/// `APHRODITE_POLL_WORKER`, TOML: `[compression] poll_worker`.
	pub Enable:bool,
}
