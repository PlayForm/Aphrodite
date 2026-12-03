//! The priority key of one candidate.

use crate::Runtime::Poll::{
	Select::Priority::Struct as Priority,
	Task::{Status::Rank::Fn as Rank, Struct as Record},
};

/// The eviction key for a task at a given position.
pub(crate) fn Fn(Task:&Record, Index:usize) -> Priority { Priority { Rank:Rank(&Task.Status), Index } }
