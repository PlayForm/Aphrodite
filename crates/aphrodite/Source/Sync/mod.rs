//! Bounded mutex acquisition, shared by the engine and the Hermes bridge.
//!
//! The gateway hosts ONE plugin instance for every session (parent, subagent,
//! delegated task). Hermes abandons a hook worker that outlives
//! `plugins.hook_callback_timeout`, and an abandoned worker keeps whatever mutex
//! it held - forever. A plain `Mutex::lock()` on that mutex therefore parks every
//! later hook dispatch until the gateway is restarted ("3 abandoned workers -
//! plugin is hung").
//!
//! [`Bounded::Fn`] is the treatment: `try_lock` in a loop behind a wall-clock
//! deadline. Callers MUST treat `None` as "degrade fail-open", never as "retry":
//! a wedged debug/telemetry lock may skip its update, a wedged registry lock may
//! hand back a throwaway state, but a hook must always return.
//!
//! The one exception is the per-session state lock, which wraps this same
//! deadline in a NAMED outcome (`Session::Lock::Outcome::Enum`) because a caller
//! there has to tell "could not look" from "looked, nothing to do".

pub mod Bounded;
