//! The parsed inventory of every source root under audit.
//!
//! One definition: the inventory. `Crate`, `Target`, `Module`, `Declaration`,
//! `Definition`, `Import`, `Reference` and `Error` are its record shape - they
//! exist only as parts of one inventory, are constructed by one builder and are
//! read by the audits as a whole, so they live here rather than in a file each.
//!
//! The inventory is a *syntax* model. It records what the declaration graph
//! says, never what macro expansion, `cfg` evaluation or trait resolution would
//! make of it.

use std::{collections::BTreeMap, path::PathBuf};

/// A module address: the segments below a target root, e.g. `["Content",
/// "Language"]`. The empty address is the target root itself.
pub(crate) type Address = Vec<String>;

/// Identifies one module: crate index, target index, address.
pub(crate) type ModuleKey = (usize, usize, Address);

/// Where a declaration or item was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Site {
	pub File:PathBuf,
	pub Line:usize,
}

/// The parsed source tree(s).
#[derive(Debug, Default)]
pub(crate) struct Struct {
	pub Roots:Vec<Crate>,
	/// Every module the declaration graph reached, keyed by crate, target and
	/// address. A file declared by two targets (a lib root and a bin root can
	/// share one) appears once per target, because the same bytes are compiled
	/// twice.
	pub Modules:BTreeMap<ModuleKey, Module>,
	/// Files the parser could not read or parse. The audit cannot vouch for them.
	pub Errors:Vec<Error>,
}

/// One `--root`: a crate's `Source/` directory.
#[derive(Debug)]
pub(crate) struct Crate {
	pub Name:String,
	pub Directory:PathBuf,
	/// Names visible at the top of a `use` path in this crate (`-` already
	/// folded to `_`), including `std`, `core` and `alloc`.
	pub Dependencies:Vec<String>,
	pub Targets:Vec<Target>,
}

/// One compilation target of a crate: the lib, or a bin.
#[derive(Debug)]
pub(crate) struct Target {
	pub Kind:Kind,
	pub Name:String,
	pub Root:ModuleKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
	Lib,
	Bin,
}

/// One module: a module file, or an inline `mod X { .. }` inside one.
///
/// Some fields (`Key`, `Inline`, `Cfg`, `DeclaredAt`) are recorded for the
/// audits card A6 adds; the four structural audits read the rest.
#[allow(dead_code)]
#[derive(Debug)]
pub(crate) struct Module {
	pub Key:ModuleKey,
	/// The directory child modules are resolved against. For a module file this
	/// is the file path without `.rs`; for an inline module it is the parent's
	/// directory joined with the inline name.
	pub Directory:PathBuf,
	/// The file that physically holds this module's items. An inline module
	/// shares its parent's file.
	pub File:PathBuf,
	/// True for an inline `mod X { .. }`, false for a module file.
	pub Inline:bool,
	/// True when the module invokes a macro at item level: such a module can
	/// define names no parser can see, so an unresolved final segment here is a
	/// limit of the tool, not a violation.
	pub Generated:bool,
	pub Cfg:Option<String>,
	pub DeclaredAt:Option<Site>,
	/// Child module declarations written in this module (`pub mod X;`).
	pub Declarations:Vec<Declaration>,
	/// Items defined in this module. An enum's variants are its constituents,
	/// not separate definitions.
	pub Definitions:Vec<Definition>,
	/// Top-level `impl` blocks. A trait impl is an inseparable constituent of
	/// the type it implements; a file whose only item is one impl is still one
	/// atomic implementation unit, so the count is recorded separately from
	/// `Definitions` rather than mixed into it.
	pub Impls:usize,
	pub Imports:Vec<Import>,
	/// Fully-qualified paths (`crate::`/`self::`/`super::`) used in this
	/// module's bodies.
	pub References:Vec<Reference>,
}

/// One `mod X;` declaration. Inline modules are their own `Module` entry and
/// are not repeated here.
#[derive(Clone, Debug)]
pub(crate) struct Declaration {
	pub Name:String,
	pub Cfg:Option<String>,
	/// A `#[path = "..."]` attribute, verbatim.
	pub Path:Option<String>,
	pub Site:Site,
}

/// One independent item definition.
///
/// `Site` is recorded for the atomicity audit card A6 adds.
#[allow(dead_code)]
#[derive(Debug)]
pub(crate) struct Definition {
	pub Name:String,
	pub Kind:DefinitionKind,
	/// An enum's variant names; empty for every other kind.
	pub Variants:Vec<String>,
	/// A test case (`#[test]`, `#[tokio::test]`, `#[rstest]`, `#[test_case]`).
	/// A test identifier is not a definition: it is preserved for discovery, and
	/// a file of test cases is one cohesive harness, not N independent items.
	pub Test:bool,
	pub Site:Site,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DefinitionKind {
	Fn,
	Struct,
	Enum,
	Trait,
	Const,
	Static,
	Type,
	Union,
	Macro,
}

/// One `use` binding, already flattened out of its tree. `use crate::A::{B, C}`
/// is two imports.
#[derive(Debug)]
pub(crate) struct Import {
	/// The path as written, with a trailing `self` collapsed onto its parent
	/// (`use crate::A::{self}` is the path `crate::A`).
	pub Segments:Vec<String>,
	pub Glob:bool,
	/// The name this binding introduces. `None` for a glob, and for `as _`.
	pub Alias:Option<String>,
	/// True for `use ::foo::bar`.
	pub Leading:bool,
	pub Cfg:Option<String>,
	pub Site:Site,
}

/// One fully-qualified path used in a body, type or pattern.
#[derive(Debug)]
pub(crate) struct Reference {
	pub Segments:Vec<String>,
	pub Site:Site,
}

/// One file the parser could not handle.
#[derive(Debug)]
pub(crate) struct Error {
	pub File:PathBuf,
	pub Detail:String,
}
