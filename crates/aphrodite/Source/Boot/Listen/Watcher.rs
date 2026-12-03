//! The config-file hot-reload watcher, in four layers and one value.
//!
//! `Target` is what a watch is aimed at - the configuration file, resolved to an
//! absolute path, plus its directory. `Source` is the platform event source: it owns
//! the `notify` watcher and the channel its events arrive on, and it knows nothing about
//! configuration. `Debounce` collapses a burst of events into one settled moment.
//! `Apply` loads the file and writes the new thresholds into every live listener. `Loop`
//! is the controller that composes those three, and `Fn` is the production wiring - the
//! only part that needs a real filesystem watch.
//!
//! `Outcome` and `Stop` are the lifecycle: whether a watch is live is a value the caller
//! reads, and stopping it is a step in the shutdown sequence rather than something left
//! to process exit.
//!
//! The split exists so the controller can be exercised with a channel a test owns:
//! nothing below `Fn` touches `notify`, and nothing above `Apply` touches a file.
//!
//! Only the compression thresholds are hot-applied; everything else a config file
//! describes needs a restart.

pub mod Apply;
pub mod Debounce;
pub mod Loop;
pub mod Outcome;
pub mod Select;
pub mod Source;
pub mod Stop;
pub mod Target;

use std::sync::Arc;

use aphrodite::Transport::State::Struct as AppState;

use crate::Boot::State::Listener::Struct as Bound;

/// Watch the configuration file and apply threshold changes to every listener.
///
/// The watch is created here, before the task is spawned, so its readiness is a fact
/// this function returns instead of a warning emitted from a task the caller never
/// holds. A watch that cannot start leaves the process running on the configuration it
/// already loaded - hot reload is a convenience, and refusing to start because `notify`
/// failed would be a worse outcome than needing a restart - but it is reported, so
/// "reload does not work here" is never a mystery.
///
/// Everything below this function is free of `notify`, which is what lets `Loop` be
/// driven from a channel a test owns.
pub fn Fn(ConfigurationPath:&str, Bound:&[Bound]) -> Outcome::Enum {
	let Target = Target::Struct::new(ConfigurationPath);
	let States:Vec<Arc<AppState>> = Bound.iter().map(|b| b.State.clone()).collect();

	let Source = match Source::Start::Fn(&Target) {
		Ok(Source) => Source,
		Err(Cause) => {
			tracing::warn!(%Cause, "config hot reload is inactive - a config change needs a restart");

			return Outcome::Enum::Inactive;
		},
	};

	tracing::info!(path = %Target.File.display(), "config file watcher active");

	Outcome::Enum::Watching(tokio::spawn(async move {
		Loop::Fn(Source, States).await;
	}))
}
