//! The FNV-1a 64-bit prime.
#![allow(non_upper_case_globals)]

/// FNV-1a 64-bit prime - the multiplier applied after each byte's XOR.
pub(crate) const Const:u64 = 0x0000_0100_0000_01B3;
