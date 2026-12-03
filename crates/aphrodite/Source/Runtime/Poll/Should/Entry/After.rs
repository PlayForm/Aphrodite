//! Post-execution predicate: the output is in hand, so the size floor applies too.

use crate::{
	Runtime::Poll::Should::{Command::Fn as Match, Entry::Project::Fn as Pair, Floor::Reach::Fn as Floor},
	Session::Identity::Command::Struct as Command,
};

/// Post-execution predicate: the output is in hand, so the size floor applies too.
///
/// `Some((identity, label))` when the command is backgroundable and the output
/// large enough to be worth tracking, `None` to let it pass through. The identity
/// is the command identity the poll worker later deduplicates on, and the label is
/// what the marker and the nudges show. `All` is the `poll_worker_all` switch,
/// passed to the one matcher so this predicate and `Before` agree.
///
/// The caller (agent bridge) is responsible for deciding *which* tools to check -
/// this function only evaluates the command string and content size.
pub fn Fn(Content:&str, command:Option<&str>, All:bool) -> Option<(Command, String)> {
	let Plan = Floor(Content).then(|| Match(command, All)).flatten()?;

	Some(Pair(Plan))
}
