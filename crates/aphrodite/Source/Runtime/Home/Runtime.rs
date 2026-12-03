//! The runtime home - the Aphrodite user-data folder.
//!
//! Same two-answer split as `Hermes/`: `Fn` degrades to `.`, `Opt` reports
//! `None`. The precedence chain itself lives in `Opt.rs` and is the single
//! decision the whole crate reads; nothing else may re-derive it.
//!
//! `RuntimeHome`: the user-data folder with a degraded fallback.

pub mod Opt;

use std::path::PathBuf;

use self::Opt::Fn as Opt;

/// Runtime home (the user-data folder that holds `aphrodite.toml`,
/// `binaries/`, `directives/`, `ccr.db`, logs).
///
/// Degrades to `.` (never fails) - [`Opt::Fn`] distinguishes the degraded case
/// for callers that need it. The `.` fallback is not a usable home: it exists
/// so a misconfigured process reads a relative path and fails on the first
/// file operation instead of panicking during resolution.
pub fn Fn() -> PathBuf { Opt().unwrap_or_else(|| PathBuf::from(".")) }
