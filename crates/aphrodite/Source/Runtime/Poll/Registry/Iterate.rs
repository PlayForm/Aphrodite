//! Oldest-first iteration.
//!
//! Walk the tasks oldest-first.

use crate::Runtime::Poll::{Registry::Reader::Struct as Reader, Task::Struct as Record};

/// Every task, in insertion order.
pub(crate) fn Fn<'a>(This:&'a Reader<'_>) -> impl Iterator<Item = &'a Record> { This.Tasks.iter() }
