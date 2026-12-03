//! Invariant 6 - `Ownership`: advisory placement cross-check.
//!
//! **Advisory by design.** Placement judgement cannot be mechanised: whether a
//! definition belongs to one bounded context or another is a product decision,
//! read from consumers and contracts, not from a path. This audit therefore
//! reports *suspicions*, and the crate's exit code ignores them - `ownership`
//! is never selected by CI and never fails a run.
//!
//! Two mechanical questions, both derived from the product ownership map in
//! `aphrodite-source-relations`:
//!
//! 1. **Known context.** Every top-level directory that holds Rust under a
//!    `--root` must be one of the contexts that map names. A new top-level
//!    directory is a context the map has not agreed to yet.
//! 2. **One relational address.** The same relation+subject address below two
//!    different contexts (`Content/Parse/Git` beside `Session/Parse/Git`) means
//!    one semantic key is claimed twice. That is the shape that later becomes a
//!    duplicate implementation.
//!
//! Two exclusions are structural, not concessions: `ABI/` mirrors every core
//! operation by contract (one file per exported symbol, named for the operation
//! it projects, so `ABI/Compress` beside `Content/Compress` is the boundary
//! doing its job), and a `Test` namespace under each context is that context's
//! harness, not a second owner.
//!
//! A definition whose path claims a context the map assigns to another context
//! is exactly the suspicion this cannot prove, so the audit says so in the
//! report instead of guessing: it is the reader's call, with the file in hand.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Inventory, Report};

/// The core crate's contexts, transcribed from `aphrodite-source-relations`
/// ("Bounded contexts (core crate)") plus the two boundaries that map keeps:
/// `Boot` is binary-owned and `Hook` is the adapter the C ABI and the Hermes
/// bridge both dispatch into.
const CORE:&[&str] = &[
	"ABI",
	"Boot",
	"Configuration",
	"Content",
	"Context",
	"Hook",
	"Runtime",
	"Session",
	"Setup",
	"Transport",
];

/// The bridge crate's contexts: the tool families, plus the real boundaries the
/// map keeps for hook events, health, directives, debugging, sessions and the
/// configuration adapter.
const HERMES:&[&str] = &[
	"ABI",
	"Bin",
	"Configuration",
	"Debug",
	"Directive",
	"Guard",
	"Health",
	"Hook",
	"Session",
	"Tool",
];

pub(crate) fn Fn(inventory:&Inventory::Struct) -> Vec<Report::Violation> {
	let mut violations = Vec::new();
	for (index, krate) in inventory.Roots.iter().enumerate() {
		let allowed:&[&str] = if krate.Name == "aphrodite-hermes" { HERMES } else { CORE };
		let mut contexts:BTreeSet<&str> = BTreeSet::new();
		// Relation+subject address below a context -> the contexts claiming it.
		let mut addresses:BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();

		for (key, module) in &inventory.Modules {
			if key.0 != index {
				continue;
			}
			let Some(context) = key.2.first() else {
				continue;
			};
			contexts.insert(context);
			// Only a definition-bearing address is a semantic key. A
			// declaration-only module is a namespace, and two namespaces named
			// `Parse` under two contexts claim nothing from each other.
			let claims = module.Definitions.iter().any(|definition| !definition.Test) || module.Impls > 0;
			if claims && key.2.len() >= 2 && context.as_str() != "ABI" {
				if key.2.last().map(String::as_str) == Some("Test") {
					continue;
				}
				addresses.entry(key.2[1..].join("/")).or_default().insert(context);
			}
		}

		for context in &contexts {
			if allowed.contains(context) {
				continue;
			}
			violations.push(Report::Violation::New(
				"ownership",
				"context",
				&krate.Directory.join(context),
				0,
				format!(
					"`{context}/` is not a context the product map names for `{}`; confirm the owner before the tree \
					 treats it as one (allowed: {})",
					krate.Name,
					allowed.join(", ")
				),
			));
		}

		for (address, owners) in &addresses {
			if owners.len() < 2 {
				continue;
			}
			let owners:Vec<&str> = owners.iter().copied().collect();
			let path = krate.Directory.join(owners[0]).join(address.replace('/', "/"));
			violations.push(Report::Violation::New(
				"ownership",
				"address",
				&path,
				0,
				format!(
					"`{address}` is claimed under {} contexts ({}): one semantic key, one owner - confirm which \
					 context owns it",
					owners.len(),
					owners.join(", ")
				),
			));
		}
	}
	violations
}
