//! Registering the installed plugin with Hermes, as an outcome rather than a
//! success flag.
//!
//! The last step of setup: `hermes plugins enable aphrodite`, so Hermes picks the
//! loader up on its next start. Everything the plugin needs is already on disk by
//! the time this runs, which is what makes a failure here a registration problem
//! rather than an install problem.
//!
//! Implementation detail: `Limit` (constant) used only by `Fn`.

pub mod Await;
pub mod Capture;
pub mod Outcome;

use std::{
	process::{Command, Stdio},
	time::{Duration, Instant},
};

/// How long the registration command may run before setup stops waiting for it.
///
/// `hermes plugins enable` answers in about a second on a healthy install. It has
/// been observed to block for minutes when the gateway holds the lock the CLI
/// wants during a plugin reload, and setup's contract with it is one sentence -
/// tell Hermes the plugin exists. A command that has not said that by now has not
/// said it, and waiting longer only turns a slow registration into a hung
/// installer.
const Limit:Duration = Duration::from_secs(60);

/// Run `hermes plugins enable aphrodite` and report what happened.
///
/// The status is matched on its **exit code**, not on `success()`: `Some(0)` is the
/// only success, a signal death has no code, and any other code is the command
/// refusing. That is one match over the value the process actually produced, where
/// `success()` would collapse the three cases into a boolean and force a second
/// branch to recover them.
///
/// The run is bounded (`Limit`): the command is polled and killed at the deadline
/// instead of waited on forever. Its stderr is captured through a pipe rather than
/// inherited, so nothing it writes can hold setup's own output open - the failure
/// that made `aphrodite setup | tail` hang even after the proxy was detached.
///
/// It is not verification and it does not present anything: the caller decides
/// whether `NotStarted` fails the run and how to render the rest.
pub(crate) fn Fn() -> Outcome::Enum {
	let mut Process = match Command::new("hermes")
		.args(["plugins", "enable", "aphrodite"])
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::piped())
		.spawn()
	{
		Ok(Process) => Process,
		Err(e) => return Outcome::Enum::NotStarted { Cause:e.to_string() },
	};

	match Await::Poll::Fn(&mut Process, Instant::now() + Limit) {
		Await::Enum::Exited(Status) => {
			let Stderr = Capture::Fn(&mut Process);

			match Status.code() {
				Some(0) => Outcome::Enum::Zero,
				Code => Outcome::Enum::NonZero { Code, Stderr },
			}
		},
		Await::Enum::Expired => {
			let _ = Process.kill();
			let _ = Process.wait();

			Outcome::Enum::TimedOut { Seconds:Limit.as_secs(), Stderr:Capture::Fn(&mut Process) }
		},
		Await::Enum::Failed => {
			Outcome::Enum::NotStarted { Cause:"the registration process could not be waited on".to_string() }
		},
	}
}
