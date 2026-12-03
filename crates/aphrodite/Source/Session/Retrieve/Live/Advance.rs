//! Advance a live container's progress.
//!
//! Two halves, because they fail differently: `Fn` computes the progress value
//! and cannot fail, `Write` persists it and must not be able to fail the request.

pub mod Write;

use crate::Session::Retrieve::{
	Live::Container::Struct as Container,
	Page::Mode::Enum as Mode,
	Progress::Struct as Progress,
};

/// The progress a container retrieve reports, after this response.
///
/// The container's own size is what "delivered" means when the request asks for the
/// document to its end - an `Exact` retrieve, or a window with an unlimited tail - because
/// that response carries the remainder. Any other window carries part of it, so the bytes
/// this response served are added to what arrived before, capped at the container's size.
///
/// `Complete` is derived from `Arrived` rather than carried alongside it: the old pair
/// `Complete = FinalResolve || BytesArrived >= Size` could disagree with its own arithmetic,
/// and with the size substituted for a final resolve the two always agree, so the second
/// flag had nothing left to say.
///
/// A partial window's count includes the `[lines ...]` header, as it always has: the field
/// is an approximation of what the caller received, not a byte count of the document.
pub(crate) fn Fn(Mode:&Mode, Container:&Container, Served:usize) -> Progress {
	let Served = match Mode {
		Mode::Exact | Mode::Window { Limit: None, .. } => Container.Size,
		Mode::Window { .. } => Served.min(Container.Size),
	};
	let Arrived = Container.Arrived.saturating_add(Served).min(Container.Size);

	Progress {
		Count:Container.Count,
		Granularity:Container.Granularity,
		Total:Container.Size,
		Arrived,
		Complete:Arrived >= Container.Size,
	}
}

