//! The Hermes home - the parent of the plugin loader and of every file Hermes
//! itself owns.
//!
//! Two answers, one file each: the degraded form (`Fn`, `.` when nothing
//! resolves) and the honest form (`Opt`, `None` when nothing resolves). The
//! split exists so a caller that must fail loudly - `aphrodite setup` writing
//! into `plugins/aphrodite` - can tell "no home" apart from "home is `.`".
//!
//! `HermesHome`: the Hermes home with a degraded fallback.

pub mod Opt;

use std::path::PathBuf;

use self::Opt::Fn as Opt;

/// Hermes home: `$HERMES_HOME` when set (expanded), else the platform user
/// home + `.hermes`. Mirrors the plugin shim's `_hermes_home()` and
/// `hermes_constants.get_hermes_home()`: context override -> env var ->
/// platform default.
///
/// Degrades to `.` when nothing resolves - it never fails, because every
/// caller on a live path would otherwise have to invent a policy. A caller
/// that must distinguish the degraded case asks [`Opt::Fn`] instead.
pub fn Fn() -> PathBuf { Opt().unwrap_or_else(|| PathBuf::from(".")) }
