//! Reading the stderr the registration command left behind.

use std::{io::Read, process::Child};

/// Everything the command wrote to stderr, read after it has stopped.
///
/// The pipe is drained only once the child is gone - exited, or killed on the
/// deadline - so the read cannot block: a finished child has closed its end. It is
/// read for the message setup prints, never parsed; the command's own words are
/// more useful than a summary of them.
pub(crate) fn Fn(Process:&mut Child) -> String {
	let mut Text = String::new();

	let _ = Process.stderr.take().map(|mut Pipe| Pipe.read_to_string(&mut Text));

	Text
}
