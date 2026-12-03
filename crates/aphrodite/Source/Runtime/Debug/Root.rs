//! The root session id - what the log file is named after.
//!
//! One static, one writer (`Note`) and one reader (`Current`). The
//! id is published by the Hermes bridge and persisted by it too, which is why
//! the reader falls back to the `session.current` file: a fresh process starts
//! with the static empty and must still target the same per-session log.

pub mod Current;
pub mod Note;
pub mod Store;

use std::sync::{Mutex, OnceLock};

/// The most recently seen ROOT session id (published by the Hermes bridge's
/// `record_session`). Persisted across process restarts via the
/// `session.current` file, which the bridge also writes.
///
/// A `Mutex<String>` rather than an atomic pointer: the id is written once per
/// session and read on every log line, and a `String` behind a mutex keeps the
/// read path allocation-free without leaking a boxed value per session.
pub(crate) static Static:OnceLock<Mutex<String>> = OnceLock::new();
