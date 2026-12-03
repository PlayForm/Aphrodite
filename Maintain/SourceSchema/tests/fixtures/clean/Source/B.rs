//! Fixture: a sibling that imports by `crate::` and aliases a type.

use crate::A::C::Struct as Item;

pub fn Fn(Value: Item) -> usize {
	crate::A::C::Fn() + Value.Value
}
