//! Waiting for a child process until a deadline, never past it.
//!
//! Implementation detail: `Poll` (constant) used only by `Fn`.

use std::{
	process::Child,
	time::{Duration, Instant},
};

use super::Enum;

/// How often the wait looks at the child.
const Poll:Duration = Duration::from_millis(50);

/// Wait for `Process` until `Deadline`, and say which of the three endings happened.
///
/// `Child::wait` has no timeout, and the one command setup runs is a CLI that can
/// block on the gateway's plugin lock while a reload is in flight. That is how
/// `aphrodite setup` once sat for three minutes with every artifact already
/// written: the install had succeeded and the registration call never returned.
/// This is the bound - the child is polled, the deadline is checked between
/// polls, and expiry is reported as a value the caller acts on (it kills the
/// child) instead of a hang.
///
/// It is a recursion over time rather than a loop: each call is one poll and the
/// last call answers. The frame is a handful of words, so a 60 s bound at 50 ms
/// is ~1200 tiny frames - nothing against the stack an installer runs on.
pub(crate) fn Fn(Process:&mut Child, Deadline:Instant) -> Enum {
	match Process.try_wait() {
		Ok(Some(Status)) => Enum::Exited(Status),
		Ok(None) => {
			Instant::now()
				.lt(&Deadline)
				.then(|| {
					std::thread::sleep(Poll);

					Fn(Process, Deadline)
				})
				.unwrap_or(Enum::Expired)
		},
		Err(_) => Enum::Failed,
	}
}
