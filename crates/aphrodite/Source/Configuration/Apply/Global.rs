//! The appliers that write process globals instead of state.
//!
//! Hooks, the dylib entry points and the poll worker run without an
//! `AphroditeState`, so the preview cap, the marker grammar and the template
//! renderer have to be reachable without one. `Rendering` is what a document says
//! those globals should be; `Publish` is the one place they are written; `Global` is the
//! convenience entry that builds one from a document.
//!
//! This is deliberately not part of `Apply::Startup`: state appliers are per
//! session, and these are per process. Mixing the two is what let a reload publish
//! the globals zero times or N times depending on which session locks were free.
//!
//! Publishing this document's rendering settings into the process globals.
//!
//! Schema index: the namespace over these 2 child modules; no definition of its own.

pub mod Publish;
pub mod Rendering;

use super::super::Document::Struct;

impl Struct {
	/// Publish every process-global rendering setting from this document.
	///
	/// One call, once per load - not once per session. The globals are process-wide
	/// facts about one document, so publishing them from inside a per-session loop
	/// made the number of publications depend on how many sessions happened to be
	/// reachable: zero when every session lock was unavailable, N when several were,
	/// and a torn pair whenever two of those N interleaved.
	///
	/// `Apply::Startup::Fn` and `Apply::Reload::Fn` write state and nothing else; this is the
	/// separate act of telling the stateless renderers what the document says.
	pub fn Global(&self) { Publish::Fn(&Rendering::Struct::from(self)) }
}
