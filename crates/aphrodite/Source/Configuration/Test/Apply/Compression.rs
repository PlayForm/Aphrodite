//! `[compression]` appliers - engine thresholds, runtime toggles, debug level
//! and the chain-split bounds.

use std::collections::HashMap;

use super::super::Shared::{CwdGuard, Guarded};
use crate::Configuration::Document::Struct as Configuration;

// ── T16 (F3): `Startup` must read the TOML key/env var that
// actually ships (`ToolThresholdToken`/`APHRODITE_TOOL_THRESHOLD_TOKEN`)
// - the old `ToolThreshold`/`APHRODITE_TOOL_THRESHOLD` names exist in no
// shipped TOML or doc, so wiring this up without the rename would have
// silently resolved to the default forever. ──
#[test]
fn TestStartupReadsToolThresholdTokenKey() {
	let mut cfg = Configuration::default();
	cfg.Set("APHRODITE_TOOL_THRESHOLD_TOKEN", "777");
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert_eq!(State.Configuration.ToolThreshold, 777);
}

#[test]
fn TestStartupFromTomlTable() {
	let cfg = Configuration {
		raw:"[compression]\ntool_threshold_token = 321\n".parse().unwrap(),
		Overrides:HashMap::new(),
		ParseFailure:None,
	};
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert_eq!(State.Configuration.ToolThreshold, 321);
}

// ── 05-T5 (P1): `[flow] budget_chars` (+ env override) resolves into
// `state.flow_budget_chars`; default is 4000. ──
#[test]
fn TestFlowBudgetFromToml() {
	let cfg = Configuration {
		raw:"[flow]\nbudget_chars = 1234\n".parse().unwrap(),
		Overrides:HashMap::new(),
		ParseFailure:None,
	};
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert_eq!(State.Configuration.FlowBudgetChars, 1234);

	// Env override wins over TOML.
	let mut Cfg2 = Configuration::default();
	Cfg2.Set("APHRODITE_FLOW_BUDGET_CHARS", "555");
	let mut State2 = crate::Session::State::Struct::default();
	Guarded(&Cfg2, &mut State2);
	assert_eq!(State2.Configuration.FlowBudgetChars, 555);

	// Absent everywhere => default 4000.
	let mut State3 = crate::Session::State::Struct::default();
	Guarded(&Configuration::default(), &mut State3);
	assert_eq!(State3.Configuration.FlowBudgetChars, 4000);
}

// ── Poll-worker config flag ──────────────────────────────

#[test]
fn TestPollWorkerEnabledDefaultTrue() {
	let cfg = Configuration::default();
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert!(State.PollWorker.Enable, "poll_worker must default to true");
}

#[test]
fn TestPollWorkerDisabledViaEnvironmentOverride() {
	let mut cfg = Configuration::default();
	cfg.Set("APHRODITE_POLL_WORKER", "false");
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert!(!State.PollWorker.Enable);
}

#[test]
fn TestPollWorkerDisabledViaToml() {
	let cfg = Configuration {
		raw:"[compression]\npoll_worker = false\n".parse().unwrap(),
		Overrides:HashMap::new(),
		ParseFailure:None,
	};
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert!(!State.PollWorker.Enable);
}

// ── `poll_worker_all`: background every terminal command, not only the
// known-slow prefixes. Default OFF - the prefix table is the safe mode. ──

#[test]
fn TestPollWorkerAllDefaultFalse() {
	let mut State = crate::Session::State::Struct::default();
	Guarded(&Configuration::default(), &mut State);
	assert!(!State.PollWorker.All, "poll_worker_all must default to false");
}

#[test]
fn TestPollWorkerAllViaToml() {
	let cfg = Configuration {
		raw:"[compression]\npoll_worker_all = true\n".parse().unwrap(),
		Overrides:HashMap::new(),
		ParseFailure:None,
	};
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert!(State.PollWorker.All, "poll_worker_all must resolve from TOML");
}

#[test]
fn TestPollWorkerAllViaEnvironmentOverride() {
	let mut cfg = Configuration::default();
	cfg.Set("APHRODITE_POLL_WORKER_ALL", "1");
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert!(State.PollWorker.All, "env override must enable poll_worker_all");
}

// ── DEV-ONLY debug logger (crate::debug, temporary instrumentation):
// `APHRODITE_DEBUG` must be captured into `state.debug_level` at config
// load (0 = off default, 1 = on, 2 = verbose, >2 clamps to 2). ──
#[test]
fn TestAphroditeDebugEnvironmentSetsStateLevel() {
	let _G = CwdGuard.get_or_init(|| std::sync::Mutex::new(())).lock().unwrap();
	const Key:&str = "APHRODITE_DEBUG";
	let Backup = std::env::var(Key).ok();
	unsafe { std::env::remove_var(Key) };

	// Absent => 0 (off - byte-identical behavior when unset).
	let mut State = crate::Session::State::Struct::default();
	Guarded(&Configuration::default(), &mut State);
	assert_eq!(State.Configuration.DebugLevel, 0, "absent APHRODITE_DEBUG must leave debug off");
	assert!(
		!crate::Runtime::Debug::Level::Enabled::Fn(),
		"process-global level must mirror 0"
	);

	[("1", 1u8), ("2", 2u8), ("3", 2u8)].into_iter().for_each(|(Value, Expected)| {
		unsafe { std::env::set_var(Key, Value) };
		let mut State = crate::Session::State::Struct::default();
		Guarded(&Configuration::default(), &mut State);
		assert_eq!(State.Configuration.DebugLevel, Expected, "APHRODITE_DEBUG={Value:?}");
	});

	unsafe { std::env::remove_var(Key) };
	match Backup {
		Some(v) => {
			unsafe { std::env::set_var(Key, v) };
		},
		None => {},
	}
	// Leave the process-global logger off for the rest of the suite.
	crate::Runtime::Debug::Level::Set::Fn(0);
}

// ── Opt-in config auto-reload key: `[compression] auto_reload`
// (env `APHRODITE_AUTO_RELOAD`), default OFF. When true the dylib
// watches aphrodite.toml and re-applies config fields on change. ──
#[test]
fn TestAutoReloadResolution() {
	// TOML true.
	let cfg = Configuration {
		raw:"[compression]\nauto_reload = true\n".parse().unwrap(),
		Overrides:HashMap::new(),
		ParseFailure:None,
	};
	let mut State = crate::Session::State::Struct::default();
	Guarded(&cfg, &mut State);
	assert!(State.Configuration.AutoReload, "auto_reload must resolve from TOML");

	// Default off.
	let mut State2 = crate::Session::State::Struct::default();
	Guarded(&Configuration::default(), &mut State2);
	assert!(!State2.Configuration.AutoReload, "auto_reload must default to off");

	// ── Env override wins.
	let mut Cfg3 = Configuration::default();
	Cfg3.Set("APHRODITE_AUTO_RELOAD", "1");
	let mut State3 = crate::Session::State::Struct::default();
	Guarded(&Cfg3, &mut State3);
	assert!(State3.Configuration.AutoReload, "env override must enable auto_reload");
}
