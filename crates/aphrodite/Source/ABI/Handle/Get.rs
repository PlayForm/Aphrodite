/// Look up a session's handle and clone its `Arc` out from under the table
/// lock, which is dropped before returning - callers lock the per-session
/// mutex separately so the table lock is never held across state access.
///
/// `Identity` is the decimal value the caller received from `AphroditeInit`;
/// `None` means no live session has that identity.
pub(crate) fn Fn(Identity:usize) -> Option<crate::ABI::Handle::Registry::Session::Type> {
	crate::ABI::Handle::Registry::Handles::Static.Resolve(Identity)
}
