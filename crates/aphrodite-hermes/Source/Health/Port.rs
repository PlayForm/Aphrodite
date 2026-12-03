//! The proxy port pair, resolved from the environment once per call.
//!
//! Two Hermes Agent instances on one machine each need their own proxy pair,
//! so the ports are overridable (`aphrodite setup --cache-port/--token-port`
//! writes them into the environment). A malformed override must be LOUD and
//! fall back to the default - silently ignoring it leaves an operator unable
//! to tell "my override didn't apply" from "I didn't set an override".
//!
//! This leaf is the environment read and nothing else: the resolution itself is
//! `Resolve::Fn`, which takes the lookup as an argument so it can be proved
//! without mutating the process environment.

pub mod Cache;
pub mod Resolve;
pub mod Token;

use self::{Cache::Const as Cache, Token::Const as Token};

/// Resolve the cache/token proxy ports for this process.
///
/// Reads `APHRODITE_CACHE_PORT` / `APHRODITE_TOKEN_PORT` from the environment
/// so that multiple concurrent Hermes Agent instances on the same machine can
/// each be pointed at their own proxy pair (see `aphrodite setup --cache-port
/// / --token-port`), falling back to the historical 9797/9798 defaults.
pub(crate) fn Fn() -> (u16, u16) { Resolve::Fn(|Var| std::env::var(Var).ok()) }
