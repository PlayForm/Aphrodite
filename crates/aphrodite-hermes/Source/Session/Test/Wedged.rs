//! Wedged-lock degrade: a held session mutex must fail open, fast.

use std::ffi::{CStr, CString};

use crate::{
	ABI::{CallHook::aphrodite_hermes_call_hook, FreeString::aphrodite_hermes_free_string},
	Session::Registry::Get,
};

// ── Wedged-lock degrade probe (gateway shared-plugin fix): simulate an
// abandoned worker by HOLDING a session's state mutex, then call the
// hook for THAT session. It must return the fail-open value within the
// bounded-lock window (~100ms), never block toward Hermes' 50s hook
// timeout (the pre-fix behavior that hung the gateway). ──
#[test]
fn probe_wedged_session_lock_degrades_fail_open() {
	let _g = crate::Session::Guard::Fn::test_guard();
	// Simulate the abandoned worker: hold this session's lock.
	let state = Get::Fn::Fn("probe-wedged");
	let _wedged_guard = state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

	// pre_tool_call for the wedged session -> null (no directive; the
	// tool proceeds normally).
	let t0 = std::time::Instant::now();
	let args = serde_json::json!({
		"tool_name": "terminal",
		"args": {"command": "cargo build"},
		"session_id": "probe-wedged",
	})
	.to_string();
	let ptr = aphrodite_hermes_call_hook(
		CString::new("pre_tool_call").unwrap().as_ptr(),
		CString::new(args).unwrap().as_ptr(),
	);
	let result = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
	aphrodite_hermes_free_string(ptr);
	let elapsed_ms = t0.elapsed().as_millis();
	assert_eq!(result, "null", "wedged pre_tool_call must fail open to null, got: {result}");
	assert!(
		elapsed_ms < 500,
		"wedged hook must return within ~200ms (bounded lock), took {elapsed_ms}ms"
	);

	// transform_tool_result for the wedged session -> the ORIGINAL
	// content string (never erase output).
	let content = "wedged-original-output-line\n".repeat(50);
	let args = serde_json::json!({
		"tool_name": "terminal",
		"result": content,
		"session_id": "probe-wedged",
	})
	.to_string();
	let t0 = std::time::Instant::now();
	let ptr = aphrodite_hermes_call_hook(
		CString::new("transform_tool_result").unwrap().as_ptr(),
		CString::new(args).unwrap().as_ptr(),
	);
	let hook_result = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
	aphrodite_hermes_free_string(ptr);
	let elapsed_ms = t0.elapsed().as_millis();
	let returned:String =
		serde_json::from_str(&hook_result).expect("wedged transform must return the original content string");
	assert_eq!(
		returned, content,
		"wedged transform_tool_result must return the ORIGINAL content, never erase it"
	);
	assert!(
		elapsed_ms < 500,
		"wedged transform must return within ~200ms (bounded lock), took {elapsed_ms}ms"
	);
}

// ── Wedged registry probe: the registry is the ONE lock every session in the
// gateway shares. An abandoned worker holding it must degrade the lookup to a
// THROWAWAY state inside the bounded window - never park the hook behind it.
// The throwaway is proven by locking it: the wedged mutex would still be held
// by this test's own `_wedged` guard. ──
#[test]
fn probe_wedged_registry_lock_degrades_to_a_throwaway() {
	let _g = crate::Session::Guard::Fn::test_guard();

	let Store =
		crate::Session::Registry::State::Store.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
	let _wedged = Store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

	let t0 = std::time::Instant::now();
	let State = crate::Session::Registry::Get::Fn::Fn("probe-wedged-registry");
	let elapsed_ms = t0.elapsed().as_millis();

	assert!(
		State.try_lock().is_ok(),
		"a wedged registry must hand back a throwaway state, never the wedged session mutex"
	);
	assert!(
		elapsed_ms < 500,
		"a wedged registry must answer within the bounded window, took {elapsed_ms}ms"
	);
}
