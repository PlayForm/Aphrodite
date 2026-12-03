//! Prompt and context composition.
//!
//! The directive vocabulary lives here: the loaded and active directive set, the caps applied to
//! its bodies, the rendered context string and the runtime action vocabulary.
//!
//! Schema index: the namespace over these 4 child modules; no definition of its own.

pub mod Directive;
pub mod Flow;
/// Rhai scripting engine: user-defined micro-scripts that transform hook
/// payloads. Feature-gated so the default cdylib build doesn't link rhai.
#[cfg(feature = "scripting")]
pub mod Script;
pub mod Template;
