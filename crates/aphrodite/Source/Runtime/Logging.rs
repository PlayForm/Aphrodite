//! The one logging stack: a `tracing` subscriber with an `EnvFilter`.
//!
//! Every level of this crate - the binary, the C ABI dylib, the proxy, the
//! hook pipeline - emits through `tracing` and nothing else. There is one
//! subscriber per process and `Fn` installs it. A second call is a no-op,
//! which is what makes it safe for the binary and the dylib to both call it in
//! one process: `tracing` allows exactly one global dispatcher, and a second
//! `try_init` would otherwise turn a shared process into a startup error.
//!
//! The filter chain is `APHRODITE_LOG`, then `RUST_LOG`, then the level the
//! caller passes from its own configuration, then `info`. `APHRODITE_LOG` is
//! first because a product-specific variable must beat a shell-wide `RUST_LOG`
//! a user forgot about; `info` is last because silence is never an acceptable
//! default for a proxy - a process that logs nothing is indistinguishable from
//! a process that does nothing.
//!
//! `Stderr` is not a second stack. It is the sink for the few messages that
//! must land BEFORE any subscriber exists (a config parse failure during
//! startup, a malformed worker-thread count, a failed `setup`), where
//! `tracing` would drop every one of them on the floor.
//!
//! The DEV-ONLY `Debug` tree is deliberately not part of this module. It owns
//! the `APHRODITE_DEBUG` gate and the per-session `debug.<root>` file whose
//! bytes are a documented contract, and it feeds this stack as well
//! (`Debug::Log::Emit`) while keeping its file append direct - see that
//! module for why.
//!
//! Installing the subscriber exactly once per process.

pub mod Install;
pub mod Installed;
pub mod Level;
pub mod Stderr;

use crate::Runtime::Logging::{Install::Fn as Install, Installed::Static as Installed};

/// Install the global `tracing` subscriber; a second call is a no-op.
///
/// Two callers exist in one process - the binary (`Boot::Run`, after the config
/// is parsed so the configured level and the compact flag are known) and the
/// dylib (`AphroditeInit`) - and a host may have installed a dispatcher of its
/// own before either ran. Both facts are handled here rather than at the call
/// sites: whoever arrives first installs, and everyone after gets `Ok` because
/// the stack they asked for either already exists or was superseded by the
/// host's, which is the host's decision to make.
///
/// `Compact` selects the format and `Configured` is the caller's configured
/// level; both are ignored on a second call, because the first subscriber's
/// shape is the process's shape. That is why the binary installs after the
/// config load and not at the top of `main`: a `--log-compact` run would
/// otherwise be silently upgraded to the structured format by an earlier,
/// env-only install.
///
/// An install that genuinely fails (no global dispatcher, and `try_init`
/// rejected the build) is reported once and then memoised - retrying cannot
/// succeed, and a hot path calling this repeatedly must not pay for the
/// attempt.
pub fn Fn(Compact:bool, Configured:Option<tracing::Level>) -> anyhow::Result<()> {
	let Outcome = Installed.get_or_init(|| {
		match tracing::dispatcher::has_been_set() {
			true => Ok(()),
			false => {
				match Install(Compact, Configured) {
					Ok(()) => Ok(()),
					// Lost a race with another thread between the check above and
					// the install: the stack exists, so this is not a failure.
					Err(Error) => {
						match tracing::dispatcher::has_been_set() {
							true => Ok(()),
							false => Err(format!("{Error:#}")),
						}
					},
				}
			},
		}
	});
	match Outcome {
		Ok(()) => Ok(()),
		Err(Message) => Err(anyhow::anyhow!("{Message}")),
	}
}
