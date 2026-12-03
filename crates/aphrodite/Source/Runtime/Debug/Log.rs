//! The append itself.
//!
//! `Fn` is the record writer at the process-global level, `At` is the same
//! writer at an explicit level, `Verbose` is the level-2-only variant,
//! `Sanitize` is the one-line guarantee that a value cannot break the record,
//! and `Emit` is the same record handed to the `tracing` stack. Every writer
//! funnels into `At`, so the file format has exactly one implementation and
//! the two destinations can never disagree about what happened.

pub mod At;
pub mod Emit;
pub mod Sanitize;
pub mod Verbose;

use crate::Runtime::Debug::Level::Get::Fn as Level;

/// Log at the process-global level (stateless call sites).
///
/// The stateless variant exists for code that has no `AphroditeState` in hand -
/// the template renderer, the marker formatter. It reads the mirror the config
/// loader published rather than threading a level through every signature.
pub fn Fn(Event:&str, Kv:&[(&str, String)]) { self::At::Fn(Level(), Event, Kv); }
