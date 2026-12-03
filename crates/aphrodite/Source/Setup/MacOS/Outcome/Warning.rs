//! The line an outcome carries, when it carries one.

use crate::Setup::MacOS::Outcome;

/// The warning this outcome wants printed, if any.
pub fn Fn(Outcome:Outcome::Enum) -> Option<String> {
	match Outcome {
		Outcome::Enum::Done => None,
		Outcome::Enum::Warned(Warning) => Some(Warning),
	}
}
