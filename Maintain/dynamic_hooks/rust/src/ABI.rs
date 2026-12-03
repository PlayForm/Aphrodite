//! The C ABI surface, one file per exported symbol.
//!
//! These signatures NEVER change. New hooks are added inside `CallHook`.
//!
//! Every `aphrodite_*` export is declared here as its own module, named by the
//! domain the symbol serves (`Hooks`, `CallHook`, `Version`, `FreeString`), and
//! every one of those modules defines exactly one `#[no_mangle] pub extern "C"
//! fn` whose identifier is the real symbol. The symbol name is the ABI
//! contract - `Maintain/dynamic_hooks/python/adapter.py` binds it with
//! `ctypes` - so unlike the rest of this crate these leaves keep their exported
//! identifier rather than taking the house-style `Fn`.

pub mod CallHook;
pub mod FreeString;
pub mod Hooks;
pub mod Version;
