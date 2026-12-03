use crate::Session::State::Struct as AphroditeState;

/// Torn-state contract (report 06 F12): `Operation` runs under `catch_unwind`, so
/// a panicking hook returns an error instead of aborting the process, but any
/// mutation `Operation` already made to `State` before panicking is NOT rolled
/// back. A panic between two steps of a multi-step mutation (e.g. `retain` then
/// `push_front` in `State::Store::Put::Put`) leaves whatever partial state existed
/// at the panic point for the next caller to observe. This crate's mutation
/// sequences are ordered so an interruption degrades to "entry missing"
/// rather than "duplicate entry" - keep that ordering if you touch them.
///
/// An unknown handle is an error, not a default: silently inventing a session
/// would answer with plausible JSON for a session that never existed.
///
/// External contract: a panic inside `Operation` answers the C string
/// `"internal error: hook panicked"`, which a host may match on; the read-shaped
/// exports that use `Lock` instead answer `"internal error: panicked"`.
///
/// The catch encloses the resolution and the lock as well as `Operation`. Nothing
/// in those two steps can panic - the poison case is recovered, not unwrapped - so
/// the widened scope is not observable, and it is what lets `Lock` be the one
/// resolution path instead of a second copy of it.
///
/// A panic here also POISONS the session mutex: `Lock` takes the guard inside
/// this catch, so the unwind drops a held guard before reaching it. The next
/// caller recovers the poison rather than failing, which is why a panicking hook
/// degrades one session instead of wedging it - and why the torn-state contract
/// above is the real statement of what a caller observes, not the poison flag.
///
/// The payload is handed to `Boundary::Panic` rather than dropped here: see that
/// leaf for why a caught payload's destructor must not run outside its catch.
pub(crate) fn Fn<T>(
	Identity:usize,
	Operation:impl FnOnce(&mut AphroditeState) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
	std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::Lock::Fn(Identity, Operation)))
		.map_err(|Payload| crate::ABI::Boundary::Panic::Fn(Payload, "internal error: hook panicked"))
		.and_then(|Inner| Inner)
}
