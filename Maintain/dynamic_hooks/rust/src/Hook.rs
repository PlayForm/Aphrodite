//! Hook implementations - this is what you edit and rebuild.
//!
//! One file per hook the dylib answers: `SessionStart` for the load
//! acknowledgement, `ToolResult` and `TerminalOutput` for the two preview
//! transforms. `ABI::CallHook` dispatches to them by the name in the
//! `aphrodite_hooks` list.

pub mod SessionStart;
pub mod TerminalOutput;
pub mod ToolResult;
