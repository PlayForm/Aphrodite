//! Serializers for the process-global state the test areas share.

pub(super) mod Globals;
pub(super) mod Guarded;

pub(super) use self::{Globals::Fn as Globals, Guarded::Fn as Guarded};

/// Tests that mutate the process cwd / env serialize on this guard - the directive
/// applier reads cwd + env vars, so two such tests running in parallel could observe
/// each other's state.
pub(super) static CwdGuard:std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
