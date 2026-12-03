//! The C ABI surface, one file per exported symbol.
//!
//! Every `aphrodite_*` export in this crate is declared here as its own module,
//! named by the domain the symbol serves (`Compress`, `Reload`, `Stage2`, ...),
//! and every one of those modules defines exactly one `#[unsafe(no_mangle)] pub
//! extern "C" fn` whose identifier is the real symbol. The symbol name is the
//! ABI contract - cbindgen generates `_bindings.py` from it, the Hermes plugin
//! calls it by name, and `Maintain/check_ffi_contract.py` asserts it - so unlike
//! the rest of the crate these leaves keep their exported identifier rather than
//! taking the house-style `Fn` name.
//!
//! Shared machinery sits beside the exports and is not exported itself:
//!
//! - `Boundary` - the one adapter: panic interception, error conversion,
//!   serialisation and ownership transfer. An export body is one fallible
//!   operation and the boundary owns everything else.
//! - `Guard` - the caller-string reader, the payload validator, and the
//!   rejection primitive the validator is built from.
//! - `Handle` - the session registry and the per-session lock.
//! - `Configuration` - the settable keys and the reload assessment, both
//!   parsed outside the session lock and applied inside it.
//! - `Route` - the dispatch routing table, decoded and prepared before the
//!   session lock is taken.
//! - `Stateful` - the `stateful!` shape.
//!
//! Schema index: the namespace over these 32 child modules; no definition of its own.

// `macro_rules!` is textually scoped: this declaration must stay above the
// modules that expand the macro (`Compress`, `Transform`, `Terminal`), or their
// call sites fail with "cannot find macro `stateful` in this scope".
#[macro_use]
pub(crate) mod Stateful;

pub mod Boundary {
	//! The C ABI boundary: one adapter every export routes through.
	//!
	//! Before this directory existed, every export repeated the same five steps -
	//! read the caller's C string, validate it, run the operation, convert an
	//! `anyhow::Error` into `{"error": ...}`, hand the `CString` over - and the
	//! repetition was where the shapes diverged. Now each step has one home:
	//!
	//! - `Answer` is what a successful operation produces: a JSON envelope or raw
	//!   text. Two shapes, because the ABI really has two (`AphroditeRetrieve` and
	//!   the other text exports answer with the payload itself, not a wrapper).
	//! - `Run` is the panic boundary. It catches an unwind and turns it into
	//!   `{"error":"internal error: panicked"}`, which is the message the exports
	//!   that do not take a handle have always answered. The caught payload is handed
	//!   to `Panic` rather than dropped, because a payload's destructor runs outside
	//!   the catch that produced it and a panicking destructor would unwind again -
	//!   across the `extern "C"` boundary.
	//! - `Panic` is the payload's disposition: it is forgotten, never dropped, and
	//!   whatever `&str`/`String` it carries is logged before it goes. The policy and
	//!   its cost are stated there.
	//! - `State` adds the session: it decodes the handle and runs the operation
	//!   under that session's own lock. `State::Fn` goes through
	//!   `Handle::Guard`, whose inner `catch_unwind` answers
	//!   `"internal error: hook panicked"`; `State::Bare` does not, so the panic
	//!   reaches `Run` and keeps the `"internal error: panicked"` wording the
	//!   read-shaped exports have always had.
	//! - `Failure` builds the `{"error": ...}` envelope from an `anyhow::Error`.
	//! - `Render` composes failure and transfer: an outcome, right or wrong,
	//!   becomes the pointer the caller receives.
	//! - `Transfer` is the ownership handover, and the one place a payload with an
	//!   interior NUL is neutralised before it can truncate the C string.
	//!
	//! An export body is therefore one fallible operation: it names what it needs
	//! and returns `Ok(Answer::Enum::JSON(..))`, with no envelope, no pointer and
	//! no panic handling of its own.

	pub mod Answer;
	pub mod Failure;
	pub mod Handle;
	pub mod Panic;
	pub mod Render;
	pub mod Run;
	pub mod State;
	pub mod Transfer;
}

pub mod CallHook;

pub mod Catalog;

pub mod Classify;

pub mod Compress;

pub mod Configuration {
	//! Configuration writes and reloads: parse outside the lock, apply inside it.
	//!
	//! Both paths have the same shape and the same reason. A configuration write
	//! reads a key and a value off the caller's pointers, decides what that means,
	//! and only then touches session state; a reload reads and parses a file and
	//! only then touches session state. In both cases the decision is a value
	//! produced before the session lock is taken, so a slow parse never blocks
	//! another session's call - and in the reload case, never holds the table lock
	//! across disk I/O.
	//!
	//! - `Update` - one configuration write, already parsed into its field's type.
	//! - `Outcome` - what became of a write, including the two ignored cases.
	//! - `Parse` - key and value text to `Update`, before the lock.
	//! - `Apply` - `Update` to session state, under the lock.
	//! - `Reload` - the file assessment and its application.

	pub mod Apply;
	pub mod Outcome;
	pub mod Parse;
	pub mod Reload {
		//! Re-reading one key from a configuration file: assess outside the lock, then
		//! apply.
		//!
		//! The reload path used to read the file inside `Handle::Guard`'s closure, holding
		//! the global handle-map mutex across disk I/O - on a slow or cold mount one
		//! handle's reload blocked every other handle's every call, and it was a trap
		//! for any future closure that called back into another `aphrodite_*` export
		//! (non-reentrant mutex, instant deadlock). The fix is the same shape the
		//! setters use: everything that touches the filesystem or a parser runs first,
		//! produces one value, and the lock is taken once to apply it.
		//!
		//! - `Assessment` - the four situations a reload can be in.
		//! - `Assess` - the file read and parse, before the lock.
		//! - `Apply` - the state mutation, under the lock.

		pub mod Apply;
		pub mod Assess;
		pub mod Assessment;
	}
	pub mod Update;
}

pub mod ConfigurationGet;

pub mod ConfigurationSet;

pub mod Destroy;

pub mod Directive;

pub mod Dispatch;

pub mod FilterLines;

pub mod FreeString;

pub mod Guard {
	//! The primitives every C ABI export calls before it touches session state:
	//! the caller-string reader, the payload validator, and the rejection primitive
	//! the validator is built from.
	//!
	//! Nothing here is exported itself, and nothing here renders a response - the
	//! panic boundary, the error conversion, the serialisation and the ownership
	//! transfer all live in `ABI::Boundary`. What is left is what belongs to the
	//! pointer and the payload rather than to the response: what did the caller hand
	//! over (`Cstr`), may this export serve it (`Content`), and how is a refusal
	//! expressed without putting its predicate back at the call site (`Reject`).

	pub mod Content;
	pub mod Cstr;
	pub mod Reject;
}

pub mod Handle {
	//! Session-handle plumbing: the process-global table, allocation, and lookup.
	//!
	//! A handle is an opaque decimal string the caller round-trips unchanged; it
	//! names one `AphroditeState` living behind its own mutex inside
	//! `Registry::Handles::Static`. Nothing here is exported to C - the exports that
	//! take a handle are one file each beside this directory, and they all reach
	//! state through `Guard` or `Lock`, so the table lock is never held across a
	//! hook body.
	//!
	//! Two layers, deliberately separate: `Registry` owns the table (initialisation,
	//! allocation, collision policy, poison recovery, lookup, removal), and
	//! `Get`/`Lock`/`Guard` own the per-session lock plus the panic boundary. An
	//! export reaches state through both, in that order.
	//!
	//! Handle lookup and the stateful-call wrappers.
	//!
	//! Three entry points, deliberately separate: `Get` resolves an identity to a
	//! session and nothing else; `Lock` is `Get` plus that session's own lock and a
	//! fallible closure under it; `Guard` is `Lock` plus the panic boundary. Every
	//! export that touches session state goes through one of them, and none ever
	//! holds the table lock.

	pub mod Get;
	pub mod Guard;
	pub mod Lock;
	pub mod Registry;
}

pub mod Hooks;

pub mod Initialise;

pub mod Preview;

pub mod Reload;

pub mod Resolve;

pub mod Retrieve;

pub mod Route {
	//! Hook-name routing: decode the request, prepare its effects, run it.
	//!
	//! `AphroditeDispatch` is one export serving thirteen commands, and the three
	//! stages are separated because they happen on three different sides of the
	//! session lock:
	//!
	//! - `Command` - the request decoded from a hook name and its JSON args. Pure:
	//!   no session, no I/O. Its variants are the whole routing table, so a name
	//!   that is not in it is `Unknown` and the match in `Run` is exhaustive.
	//! - `Prepared` - a command whose external effects have already happened.
	//!   Today that is exactly `prefetch`, whose file reads must not run under the
	//!   session lock; every other command passes through untouched.
	//! - `Decode` - the hook name and args to a `Command`, including the payload
	//!   cap that runs before anything else.
	//! - `Prepare` - a `Command` to a `Prepared`, performing the file reads.
	//! - `Run` - a `Prepared` to the JSON envelope, under the session lock.
	//!
	//! The order of those stages is the error precedence, and it is a contract:
	//! handle decoding, then the JSON parse, then the payload cap, then the span,
	//! then the file reads, then the handle's existence, then the command. Moving
	//! the handle check earlier - the obvious "validate first" tidy-up - would
	//! change which error wins and would stop the filesystem read from happening at
	//! all for an invalid handle.

	pub mod Command;
	pub mod Decode;
	pub mod Prepare;
	pub mod Prepared;
	pub mod Run;
}

pub mod Search;

pub mod SessionStart;

pub mod Stage2;

pub mod Stats;

pub mod StructExtract;

pub mod Terminal;

pub mod Transform;

pub mod Version;

#[cfg(test)]
mod Test;
