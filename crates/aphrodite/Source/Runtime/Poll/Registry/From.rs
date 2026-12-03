//! Opening the mutable view.
//!
//! Open the mutable view over a session's task deque.

use std::collections::VecDeque;

use crate::Runtime::Poll::{
	Registry::{Capacity::Struct as Capacity, Struct as Registry},
	Task::Struct as Record,
};

/// The registry over `Tasks`, at the shipped capacity.
pub(crate) fn Fn(Tasks:&mut VecDeque<Record>) -> Registry<'_> { Registry { Tasks, Bound:Capacity::Policy } }
