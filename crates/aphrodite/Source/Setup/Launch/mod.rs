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

pub mod Fn;
mod Probe;
