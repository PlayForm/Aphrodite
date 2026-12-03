//! Fixture: a module that declares one child and uses it by `self::`.

pub mod C;

pub fn Fn() -> usize {
	self::C::Fn()
}
