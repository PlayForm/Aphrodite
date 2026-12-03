//! The tool table: name -> handler, one leaf per tool family.
//!
//! Families are separate leaves so a tool can be read, tested and reviewed on its
//! own; `Fn` assembles them. The table is rebuilt per call rather than cached, so
//! a newly added family cannot be missed.
//!
//! Assembly of the tool table from its families.
//!
//! Every family contributes exactly one `(name, handler)` pair, so this module is
//! a list and nothing else: a new tool is a new leaf plus one line here, and the
//! schema/registry consistency test fails if only one of the two lands.

pub(crate) mod Catalog;
pub(crate) mod Compress;
pub(crate) mod ContextEngine;
pub(crate) mod Diff;
pub(crate) mod Directive;
pub(crate) mod File;
pub(crate) mod Prefetch;
pub(crate) mod PrefetchStatus;
pub(crate) mod Rebuild;
pub(crate) mod Reclassify;
pub(crate) mod Retrieve;
pub(crate) mod Search;
pub(crate) mod Stats;
pub(crate) mod Test;

#[cfg(debug_assertions)]
pub(crate) mod Debug;

use std::collections::HashMap;

use crate::Tool::Execute::Dispatch::Handler::Type as Handler;

/// Build the name -> handler table for every registered tool.
///
/// The table is the COLLECTION's result, never an externally mutated map: the
/// families are an iterator, the dev-only family is chained onto it, and the
/// `collect` is the whole body. A loop that inserted into a `HashMap` the caller
/// also held would make "one handler per name" a convention rather than a
/// property of the expression.
///
/// The dev-only `aphrodite_debug` family is chained LAST and only under
/// `debug_assertions`: a release dylib that registered it fails
/// `hermes plugins validate` rule 6 as an undeclared tool, because the manifest
/// declares exactly 13.
///
/// `context_engine_pre_llm` is in this table despite not being a model-visible
/// tool - it is an internal hook handler registered via
/// `ctx.register_context_engine`, and the schema/registry consistency test
/// excludes it by name for that reason.
pub(crate) fn Fn() -> HashMap<&'static str, Handler> {
	let Production = [
		Compress::Fn(),
		Retrieve::Fn(),
		Stats::Fn(),
		Catalog::Fn(),
		Search::Fn(),
		Diff::Fn(),
		Directive::Fn(),
		File::Fn(),
		Prefetch::Fn(),
		PrefetchStatus::Fn(),
		Reclassify::Fn(),
		Test::Fn(),
		Rebuild::Fn(),
		ContextEngine::Fn(),
	]
	.into_iter();

	#[cfg(debug_assertions)]
	let Development = std::iter::once(Debug::Fn());

	#[cfg(not(debug_assertions))]
	let Development = std::iter::empty::<(&'static str, Handler)>();

	Production.chain(Development).collect()
}
