//! Tiny JSON helpers (zero-dependency, no serde).
//!
//! `Extract` reads one string or scalar field out of a JSON object and
//! `Escape` renders a `&str` back into a JSON string body; both transforms in
//! `Hook/` share them.

pub mod Escape;
pub mod Extract;
