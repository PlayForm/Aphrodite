//! Starting the installed proxy as a process of its own.
//!
//! `setup` used to continue as the proxy in the same process: `Serve()` ran the
//! listeners on the installer's own runtime, so `aphrodite setup` never returned,
//! a `setup | tail` pipeline never closed its pipe, and the proxy died with the
//! shell that ran the install. Installing and running are two processes - this
//! module spawns the installed binary detached and lets setup return.
//!
//! `Probe/` answers the one question the decision needs: is something already
//! listening on that port. A proxy that is already serving is never restarted
//! from under a live session, because a second listener would only add a
//! `failed to bind` line to its log.
//!
//! Implementation detail: `Spawn` (private helper) used only by `Fn`.

mod Probe;

use std::{
	fs::OpenOptions,
	path::Path,
	process::{Command, Stdio},
	time::Duration,
};

use anyhow::Context;

use crate::{
	Configuration::CLI::Setup::Struct as SetupArgs,
	Runtime::Home,
	Setup::{Launch::Probe::Fn as Probe, Write::BinaryName},
};

/// Start the installed proxy unless both ports already answer.
///
/// The probe is what keeps a second `setup` from racing the first one for the
/// ports, and it is also what makes a re-run harmless: a proxy that is already
/// serving is left alone and named, never restarted from under a live session.
///
/// The child is started in its own process group with every stream detached -
/// that is the whole point of the module. An inherited stdout is what made
/// `aphrodite setup | tail` hang forever: the pipe stayed open for as long as
/// the proxy ran, which was forever.
pub fn Fn(Args:&SetupArgs) -> anyhow::Result<()> {
	let RuntimeHome =
		Home::Runtime::Opt::Fn().context("no runtime home resolvable (set APHRODITE_HOME, HERMES_HOME, or HOME)")?;
	let Binary = RuntimeHome.join("binaries").join(BinaryName::Const);

	match [Args.Cache, Args.Token].iter().all(|Port| Probe(*Port)) {
		true => {
			println!(
				"proxy already answering on {} / {} - not starting a second",
				Args.Cache, Args.Token
			);
			println!("  restart the gateway (or `pkill -f binaries/aphrodite`) to load the binary just installed");

			Ok(())
		},
		false => Spawn(&RuntimeHome, &Binary, Args),
	}
}

/// Spawn the installed binary, detached, with its stderr appended to the log the
/// loader also uses.
///
/// `current_dir` is the runtime home, not the caller's directory: the proxy
/// resolves `./aphrodite.toml` against its working directory, so starting it
/// from wherever `setup` happened to run is how an install ends up ignoring its
/// own configuration.
fn Spawn(RuntimeHome:&Path, Binary:&Path, Args:&SetupArgs) -> anyhow::Result<()> {
	let Log = RuntimeHome.join("proxy-stderr.log");
	let Stderr = OpenOptions::new()
		.create(true)
		.append(true)
		.open(&Log)
		.with_context(|| format!("open the proxy log {}", Log.display()))?;

	let mut Process = Command::new(Binary);
	Process
		.current_dir(RuntimeHome)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stderr);

	// Its own process group: a terminal that closes takes the foreground group
	// with it, and the proxy is not supposed to be part of the installer's
	// lifetime.
	#[cfg(unix)]
	std::os::unix::process::CommandExt::process_group(&mut Process, 0);

	let Child = Process
		.spawn()
		.with_context(|| format!("start the installed proxy {}", Binary.display()))?;

	println!("proxy started (pid {}) -> {} / {}", Child.id(), Args.Cache, Args.Token);
	println!("  log: {}", Log.display());

	// A proxy that dies on launch (missing API key, unreadable config) is the
	// one failure a spawn result cannot report: `spawn` succeeds and the child
	// exits a moment later. Give it a short grace and say what the probe saw.
	std::thread::sleep(Duration::from_millis(400));

	match [Args.Cache, Args.Token].iter().all(|Port| Probe(*Port)) {
		true => println!("  both proxies answer - `aphrodite setup` is done"),
		false => println!("  not answering yet - see {}", Log.display()),
	}

	Ok(())
}
