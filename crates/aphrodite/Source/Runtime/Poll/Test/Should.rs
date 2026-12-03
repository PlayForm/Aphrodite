//! Backgrounding decisions: the size floor, the prefix table and its
//! boundaries.

use crate::Runtime::Poll::Should::{
	Command::Prefix::Const as Slow,
	Entry::{After::Fn as After, Before::Fn as Before},
};

#[test]
fn Large() {
	let Result = After(&"x".repeat(5000), Some("cargo build --release"), false);
	assert!(Result.is_some(), "cargo build should be backgrounded");
}

#[test]
fn Tiny() {
	let Result = After("short output", Some("cargo build"), false);
	assert!(Result.is_none(), "small output should not be backgrounded");
}

#[test]
fn Unknown() {
	// Unknown command that doesn't match a slow prefix - passes through.
	let Result = After(&"x".repeat(10000), Some("some-slow-script.sh"), false);
	assert!(
		Result.is_none(),
		"unknown command should NOT be backgrounded (slow-prefix check)"
	);
}

#[test]
fn Small() {
	let Result = After("small", None, false);
	assert!(Result.is_none(), "no command + small output should not background");
}

#[test]
fn Huge() {
	// No command = can't determine if slow → passes through.
	let Result = After(&"x".repeat(10000), None, false);
	assert!(
		Result.is_none(),
		"no-command content should not be backgrounded (needs known prefix)"
	);
}

#[test]
fn Prefixes() {
	Slow.iter().take(5).for_each(|Prefix| {
		let Command = format!("{} --some-flag", Prefix);
		let Result = After(&"x".repeat(5000), Some(&Command), false);
		assert!(
			Result.is_some(),
			"prefix '{}' should trigger backgrounding for command: {}",
			Prefix,
			Command
		);
	});
}

#[test]
fn Empty() {
	let Result = After("", None, false);
	assert!(Result.is_none(), "empty content should never be backgrounded");
}

#[test]
fn Floor() {
	let Content = "x".repeat(2048);
	let Result = After(&Content, Some("cargo build"), false);
	assert!(
		Result.is_some(),
		"exactly 2048 bytes of cargo build output should be backgrounded"
	);
}

#[test]
fn Under() {
	let Content = "x".repeat(2047);
	let Result = After(&Content, Some("cargo build"), false);
	assert!(Result.is_none(), "2047 bytes should be below the minimum threshold");
}

#[test]
fn Bare() {
	let Result = After(&"x".repeat(8192), None, false);
	assert!(
		Result.is_none(),
		"no-command output should not be backgrounded (needs known prefix)"
	);
}

#[test]
fn AllUnknown() {
	let Result = After(&"x".repeat(5000), Some("some-slow-script.sh"), true);
	assert!(
		Result.is_some(),
		"poll_worker_all should background a command outside the prefix table"
	);
}

#[test]
fn AllFloor() {
	let Result = After("short output", Some("some-slow-script.sh"), true);
	assert!(Result.is_none(), "the size floor still applies under poll_worker_all");
}

#[test]
fn AllBlank() {
	let Result = After(&"x".repeat(5000), Some("   "), true);
	assert!(Result.is_none(), "a blank command has no identity to match a poll back to");
}

#[test]
fn AllNone() {
	let Result = After(&"x".repeat(5000), None, true);
	assert!(Result.is_none(), "no command means no identity, even under poll_worker_all");
}

#[test]
fn BeforeKnown() {
	assert!(Before(Some("cargo build"), false).is_some());
	assert!(Before(Some("cargo build"), true).is_some());
}

#[test]
fn BeforeUnknown() {
	assert!(Before(Some("ls"), false).is_none());
	assert!(
		Before(Some("ls"), true).is_some(),
		"poll_worker_all backgrounds every non-empty command"
	);
}
