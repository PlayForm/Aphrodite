//! The FNV-1a 64-bit parameters.
//!
//! These are the published offset basis and prime, not tunables: changing
//! either silently changes every signature the turn telemetry has already
//! recorded, which would make a repeated call look like a new one.
#![allow(non_upper_case_globals)]

/// FNV-1a 64-bit offset basis - the starting value every hash begins from.
pub(crate) const Const:u64 = 0xCBF2_9CE4_8422_2325;
