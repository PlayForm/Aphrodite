//! Handle-taking exports: decode the handle, run the operation on its session.
//!
//! `State`: a handle argument plus one fallible session operation.

pub mod Bare;

use std::os::raw::c_char;

use crate::Session::State::Struct as AphroditeState;

/// Decode the handle and run `Operation` against that session, under
/// `Handle::Guard::Fn`.
///
/// This is the shape every mutating export shares: the closure is one fallible
/// operation and the boundary owns the envelope, the panic and the ownership
/// transfer. `Guard` adds its own `catch_unwind`, so a panic inside
/// `Operation` answers `"internal error: hook panicked"` - the wording these
/// exports have always had.
pub(crate) fn Fn(
	Handle:*const c_char,
	Operation:impl FnOnce(&mut AphroditeState) -> anyhow::Result<crate::ABI::Boundary::Answer::Enum>,
) -> *mut c_char {
	let Identity = unsafe { crate::ABI::Boundary::Handle::Fn(Handle) };

	crate::ABI::Boundary::Run::Fn(move || {
		let Identity = Identity.ok_or_else(|| anyhow::anyhow!("invalid handle"))?;

		crate::ABI::Handle::Guard::Fn(Identity, Operation)
	})
}
