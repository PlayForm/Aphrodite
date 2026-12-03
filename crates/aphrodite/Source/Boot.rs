//! Boot - the startup pipeline: arguments in, live proxy listeners out.
//!
//! `Aphrodite` has two ways to start - an `aphrodite.toml` with one
//! `[[proxies]]` entry per listener, or a single CLI-invoked proxy - and they
//! converge on the same steps: assemble the configuration, install the tracing
//! subscriber, bind every listener before any of them starts serving, then serve
//! until a shutdown signal drains them. Those steps live in `Configuration`,
//! `Listen`, `Route` and `State`; [`Fn`] is the entry the binary calls.
//!
//! `Request` is the command line read once as a value, and `Worker` is the
//! runtime those two paths share. Nothing here is a second copy of `crate::Proxy`
//! - that module is the request-handling engine, and this tree only decides when
//!   and where it runs.
//!
//! Binary entry: what the command line asked for, the worker-thread count, and
//! the Tokio runtime the proxy runs on.
//!
//! These happen in this order for a reason. A request with nothing left to serve
//! never pays for a runtime; a multi-thread pool built first would leave idle
//! workers behind on `--version`, `--help` or an install-only `setup`.
//!
//! The argument list is read once, into a `Request` value, and the rest of this
//! function is one match over it. Nothing here re-tests the arguments, so the
//! precedence between the four requests lives in `Request::Read::Fn` and nowhere else.
//! The same holds one level down: whether a completed `setup` starts the proxy is
//! `--no-launch` read once, as a value, not a branch between two statements.

pub mod Banner;
pub mod Configuration {
	//! Startup configuration assembly: where the config lives, what it says, and the
	//! process-global registrations it drives.
	//!
	//! The order inside this module is load-bearing. `Path` picks the file, `Load`
	//! parses it and registers the preview cap, marker templates and template tables
	//! process-globally, and only then does `Boot::Run` install the tracing
	//! subscriber (`crate::Runtime::Logging`) - because `MultiConfiguration::Resolve` emits
	//! `tracing::info!`/`warn!` diagnostics (mode fallback, port overrides, timeout
	//! clamping) that would otherwise fire against no registered subscriber and be
	//! silently dropped.
	//!
	//! `Load` produces one `Source` - the file or the command line, never both and
	//! never neither - and every later step reads that value instead of re-deciding
	//! which configuration is in force. `Proxies` is the only step that can fail on
	//! operator error: a `[[proxies]]` entry that cannot resolve, or a standalone
	//! proxy with no API key.

	pub mod Compression;
	pub mod Credential;
	pub mod Load;
	pub mod Path;
	pub mod Proxies;
	pub mod Source;
}
pub mod Listen {
	//! The listener lifecycle: bind, watch, spawn, serve, drain.
	//!
	//! Every listener is bound before any of them serves, and that ordering is the
	//! point: a port conflict used to surface only inside a spawned task, where it
	//! logged an error and left that one listener silently dead while the other kept
	//! answering - the process exited 0 and looked healthy.

	pub mod Bind {
		//! Binding every listener and building its state, before anything serves.

		pub mod All;
		pub mod Database;
		pub mod One;
	}
	pub mod Drain;
	pub mod Serve;
	pub mod Shutdown;
	pub mod Spawn;
	pub mod Watcher;
}
pub mod Request;
pub mod Route {
	//! The axum router, one leaf per route group.
	//!
	//! `Build` is the only place the group routers are combined, and the two layers
	//! it applies are the security boundary: `RequireMgmtToken` on the restricted
	//! groups and `LoopbackOnly` on everything except `/health`. Applying either
	//! layer inside a group instead would leave the other groups unguarded, which is
	//! the one mistake this module exists to make hard.

	pub mod Build;
	pub mod CCR;
	pub mod Chat;
	pub mod Health {
		//! The health probes, split because they sit on opposite sides of every guard.

		pub mod Peer;
		pub mod Public;
		pub mod Upstream;
	}
	pub mod Management;
	pub mod Metrics {
		//! `/metrics` - the Prometheus text exposition, as one ordered table.
		//!
		//! The document is a table of `Piece` values: each piece is either one counter
		//! `Entry` (a name, a path into the stats document, and the shape of the number)
		//! or the latency histogram. `Body` renders the table in order, so the set of
		//! metrics this endpoint exposes is one list rather than a sequence of branches.
		//!
		//! Nothing here branches on a value: an absent member of the stats document
		//! contributes no line, which is what the `Option` in `Entry::Line` carries.

		pub mod Body;
		pub mod Entry;
		pub mod Histogram;
		pub mod Kind;
		pub mod Label;
		pub mod Node {
			pub mod Find;
			pub mod Read;
		}
		pub mod Piece;
		pub mod Route;
		pub mod Table;
	}
	pub mod Relay;
	pub mod Retrieve;
}
pub mod Run;
pub mod State {
	//! The state the listeners and their routes share.
	//!
	//! Two things live here: the `AppState` each listener builds once at startup
	//! (`Build`) and the record that carries it - together with the bound socket and
	//! the resolved CLI - from the bind step to the serve step (`Listener`). The
	//! record exists so the config-file watcher can reach every live `Arc<AppState>`
	//! and apply new compression thresholds to all of them, not just re-parse and
	//! log.

	pub mod Build;
	pub mod Listener;
}
pub mod Worker {
	//! The runtime this process runs the proxy on.
	//!
	//! Built after argument dispatch, never before: `--version`, `--help` and an
	//! install-only `setup` must not pay for a thread pool, and a pool built first
	//! would leave idle workers behind on a command that has nothing left to serve.

	pub mod Count;
}

use anyhow::Context;
use aphrodite::{
	Configuration::CLI::{Setup::Struct as SetupArgs, Struct as CLI},
	Setup,
};
use clap::Parser;

/// Run the `Aphrodite` binary to completion.
///
/// Owns argument dispatch and the runtime, then hands the proxy itself to
/// `crate::Boot::Run::Fn`. Returns `Ok(())` for `--version`, `--help` and a
/// completed `--no-launch` setup without ever starting a listener; a failed
/// setup exits the process directly with code 1 rather than returning, because
/// the caller has nothing left to do with the error.
pub fn Fn() -> anyhow::Result<()> {
	let Args:Vec<String> = std::env::args().collect();

	match Request::Read::Fn(&Args) {
		Request::Enum::Version => {
			println!(
				"aphrodite v{}",
				option_env!("APHRODITE_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
			);

			Ok(())
		},
		Request::Enum::Help => {
			// CLI::parse() prints help/errors and exits the process internally.
			CLI::parse();

			Ok(())
		},
		Request::Enum::Setup(SetupArgs) => AfterSetup(&SetupArgs),
		Request::Enum::Run => Serve(),
	}
}

/// A completed `setup` run: `--no-launch` stops here, anything else starts the
/// installed proxy as a process of its own.
///
/// It is deliberately not `Serve()`: the installer used to become the proxy, so
/// `aphrodite setup` never returned and any pipeline around it never closed.
fn AfterSetup(Args:&SetupArgs) -> anyhow::Result<()> {
	match Setup::Run::Entry::Fn(Args) {
		Ok(()) => Args.NoLaunch.then_some(()).map_or_else(|| Setup::Launch::Fn(Args), |()| Ok(())),
		Err(e) => {
			// The subscriber cannot exist on this path yet: `setup` runs
			// before the configuration is parsed, so this is the
			// pre-subscriber sink rather than a `tracing` event that
			// would be dropped.
			aphrodite::Runtime::Logging::Stderr::Fn(&format!("setup failed: {e:#}"));

			std::process::exit(1);
		},
	}
}

/// Build the runtime and run the proxy on it.
fn Serve() -> anyhow::Result<()> {
	// A runtime that cannot be built is a startup failure, not an invariant: the
	// caller already has a `Result`, so it is reported through it rather than
	// asserted. An `expect` here would turn "the host refused a thread pool" into a
	// panic with no context on a path that has a perfectly good error channel.
	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(Worker::Count::Fn())
		.enable_all()
		.build()
		.context("build the tokio runtime")?;

	Runtime.block_on(crate::Boot::Run::Fn())
}
