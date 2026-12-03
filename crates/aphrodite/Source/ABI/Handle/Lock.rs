use crate::Session::State::Struct as AphroditeState;

/// Resolve `Identity` and run `Operation` under its session lock, without a
/// panic guard.
///
/// An unknown handle is an error, not a default: silently inventing a session
/// would answer with plausible JSON for a session that never existed.
///
/// This is the half `Guard` is built from, and it exists as its own entry
/// point because the read-shaped exports answer a different panic string - see
/// `ABI::Boundary::State::Bare`.
pub(crate) fn Fn<T>(
	Identity:usize,
	Operation:impl FnOnce(&mut AphroditeState) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
	let Session = super::Get::Fn(Identity).ok_or_else(|| anyhow::anyhow!("invalid handle: {Identity}"))?;
	let mut State = Session.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

	Operation(&mut State)
}
