//! Is this output worth tracking?

use crate::Runtime::Poll::Should::Floor::Const as Minimum;

/// `true` when the output is large enough to be worth a poll worker.
pub(crate) fn Fn(Content:&str) -> bool { Content.len() >= Minimum }
