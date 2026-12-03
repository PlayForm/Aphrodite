//! Parse each `--root` into an inventory.
//!
//! The walk follows declarations only: a module file is visited because some
//! `mod` declaration named it, and an inline `mod X { .. }` contributes its own
//! module and recurses into its body. Nothing is discovered by guessing at file
//! names, which is the whole difference between this and the shell scripts it
//! replaces.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned;

use crate::{Graph, Inventory};

/// Parse every root into one inventory.
pub(crate) fn Fn(roots:&[PathBuf]) -> Inventory::Struct {
	let mut inventory = Inventory::Struct::default();
	for root in roots {
		let directory = match std::fs::canonicalize(root) {
			Ok(directory) => directory,
			Err(error) => {
				inventory
					.Errors
					.push(Inventory::Error { File:root.clone(), Detail:format!("root is not readable: {error}") });
				continue;
			},
		};
		let manifest = Manifest(&directory);
		let index = inventory.Roots.len();
		inventory.Roots.push(Inventory::Crate {
			Name:manifest.Name.clone(),
			Directory:directory.clone(),
			Dependencies:manifest.Dependencies.clone(),
			Targets:Vec::new(),
		});
		for target in manifest.Targets {
			let target_index = inventory.Roots[index].Targets.len();
			let key:Inventory::ModuleKey = (index, target_index, Vec::new());
			inventory.Roots[index].Targets.push(Inventory::Target {
				Kind:target.Kind,
				Name:target.Name,
				Root:key.clone(),
			});
			let children = target.Path.parent().map(Path::to_path_buf).unwrap_or_else(|| directory.clone());
			Walk(&mut inventory, key, &children, &target.Path, None, None);
		}
	}
	inventory
}

/// One crate manifest, reduced to the three facts the audit needs.
struct Manifest {
	Name:String,
	Dependencies:Vec<String>,
	Targets:Vec<Target>,
}

struct Target {
	Kind:Inventory::Kind,
	Name:String,
	Path:PathBuf,
}

/// Read the manifest beside the root. The manifest is the authority on which
/// files are target roots - a bin root (`Source/Bin/SetupHelper.rs`) is declared
/// nowhere in the module graph, so guessing from file names would call it an
/// orphan.
fn Manifest(directory:&Path) -> Manifest {
	let fallback = || {
		let mut manifest = Manifest {
			Name:directory
				.file_name()
				.and_then(|name| name.to_str())
				.unwrap_or("Source")
				.to_string(),
			Dependencies:Base(),
			Targets:Vec::new(),
		};
		for (name, kind) in [("Library.rs", Inventory::Kind::Lib), ("Main.rs", Inventory::Kind::Bin)] {
			let path = directory.join(name);
			if path.is_file() {
				manifest
					.Targets
					.push(Target { Kind:kind, Name:name.trim_end_matches(".rs").to_string(), Path:path });
			}
		}
		// A bin can name its own package's lib crate (`aphrodite::` from
		// `Source/Main.rs`), so the crate's own name is always in scope.
		manifest.Dependencies.push(manifest.Name.replace('-', "_"));
		manifest
	};

	let Some(manifest_directory) = directory.parent() else {
		return fallback();
	};
	let Ok(text) = std::fs::read_to_string(manifest_directory.join("Cargo.toml")) else {
		return fallback();
	};

	#[derive(PartialEq)]
	enum Section {
		Package,
		Lib,
		Bin,
		Dependency,
		Other,
	}

	let mut manifest = Manifest { Name:String::new(), Dependencies:Base(), Targets:Vec::new() };
	let mut section = Section::Other;

	for line in text.lines() {
		let line = line.trim();
		if line.starts_with('[') {
			section = match line {
				"[package]" => Section::Package,
				"[lib]" => {
					manifest.Targets.push(Target {
						Kind:Inventory::Kind::Lib,
						Name:String::new(),
						Path:PathBuf::new(),
					});
					Section::Lib
				},
				"[[bin]]" => {
					manifest.Targets.push(Target {
						Kind:Inventory::Kind::Bin,
						Name:String::new(),
						Path:PathBuf::new(),
					});
					Section::Bin
				},
				"[dependencies]" | "[dev-dependencies]" | "[build-dependencies]" => Section::Dependency,
				other if other.starts_with("[dependencies.") => {
					let key = other.trim_start_matches("[dependencies.").trim_end_matches(']');
					if DependencyName(key) {
						manifest.Dependencies.push(key.replace('-', "_"));
					}
					Section::Other
				},
				_ => Section::Other,
			};
			continue;
		}
		let Some((key, value)) = Split(line) else {
			continue;
		};
		match section {
			Section::Package => {
				if key == "name" {
					manifest.Name = Unquote(value).to_string();
				}
			},
			Section::Lib | Section::Bin => {
				let Some(target) = manifest.Targets.last_mut() else {
					continue;
				};
				if key == "path" {
					target.Path = manifest_directory.join(Unquote(value));
				} else if key == "name" {
					target.Name = Unquote(value).to_string();
				}
			},
			Section::Dependency => {
				if DependencyName(key) {
					manifest.Dependencies.push(key.replace('-', "_"));
				}
			},
			Section::Other => {},
		}
	}

	// Keep only the targets that live under the audited root, and drop any whose
	// path was never written (cargo's inferred `src/main.rs`).
	manifest.Targets.retain(|target| {
		!target.Path.as_os_str().is_empty()
			&& std::fs::canonicalize(&target.Path)
				.map(|path| path.starts_with(directory))
				.unwrap_or(false)
	});
	for target in &mut manifest.Targets {
		if target.Name.is_empty() {
			target.Name = target
				.Path
				.file_stem()
				.and_then(|stem| stem.to_str())
				.unwrap_or("target")
				.to_string();
		}
		if let Ok(path) = std::fs::canonicalize(&target.Path) {
			target.Path = path;
		}
	}
	if manifest.Name.is_empty() {
		manifest.Name = directory
			.file_name()
			.and_then(|name| name.to_str())
			.unwrap_or("Source")
			.to_string();
	}
	manifest.Dependencies.push(manifest.Name.replace('-', "_"));
	if manifest.Targets.is_empty() {
		return fallback();
	}
	manifest
}

/// Names every crate can use without declaring them.
fn Base() -> Vec<String> { ["std", "core", "alloc"].iter().map(|name| (*name).to_string()).collect() }

/// A dependency key, not a table or an inline array continuation.
fn DependencyName(key:&str) -> bool {
	!key.is_empty()
		&& key
			.chars()
			.all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
}

fn Split(line:&str) -> Option<(&str, &str)> {
	let (key, value) = line.split_once('=')?;
	let key = key.trim();
	if key.is_empty() {
		return None;
	}
	Some((key, value.trim()))
}

fn Unquote(value:&str) -> &str { value.trim().trim_matches('"') }

/// Visit one module file and everything it declares.
fn Walk(
	inventory:&mut Inventory::Struct,
	key:Inventory::ModuleKey,
	directory:&Path,
	file:&Path,
	declared_at:Option<Inventory::Site>,
	cfg:Option<String>,
) {
	let source = match std::fs::read_to_string(file) {
		Ok(source) => source,
		Err(error) => {
			inventory
				.Errors
				.push(Inventory::Error { File:file.to_path_buf(), Detail:format!("file is not readable: {error}") });
			return;
		},
	};
	let parsed = match syn::parse_file(&source) {
		Ok(parsed) => parsed,
		Err(error) => {
			inventory
				.Errors
				.push(Inventory::Error { File:file.to_path_buf(), Detail:format!("syntax error: {error}") });
			return;
		},
	};

	inventory.Modules.insert(
		key.clone(),
		Inventory::Module {
			Key:key.clone(),
			Directory:directory.to_path_buf(),
			File:file.to_path_buf(),
			Inline:false,
			Generated:false,
			Cfg:cfg,
			DeclaredAt:declared_at,
			Declarations:Vec::new(),
			Definitions:Vec::new(),
			Impls:0,
			Imports:Vec::new(),
			References:Vec::new(),
		},
	);
	Collect(inventory, key, directory, file, &parsed.items);
}

/// Split one module's items into declarations, definitions, imports and body
/// references, then recurse into the modules they name.
fn Collect(
	inventory:&mut Inventory::Struct,
	key:Inventory::ModuleKey,
	directory:&Path,
	file:&Path,
	items:&[syn::Item],
) {
	let mut declarations:Vec<Inventory::Declaration> = Vec::new();
	let mut definitions:Vec<Inventory::Definition> = Vec::new();
	let mut imports:Vec<Inventory::Import> = Vec::new();
	let mut references:Vec<Inventory::Reference> = Vec::new();
	let mut inline:Vec<(String, Option<String>, Vec<syn::Item>, Inventory::Site)> = Vec::new();
	let mut impls = 0usize;
	let mut generated = false;

	for item in items {
		if matches!(item, syn::Item::Impl(_)) {
			impls += 1;
		}
		match item {
			syn::Item::Mod(module) => {
				let name = module.ident.to_string();
				let cfg = Cfg(&module.attrs);
				let site = Site(module, file);
				match &module.content {
					Some((_, body)) => inline.push((name, cfg, body.clone(), site)),
					None => {
						declarations.push(Inventory::Declaration {
							Name:name,
							Cfg:cfg,
							Path:PathAttribute(&module.attrs),
							Site:site,
						})
					},
				}
			},
			syn::Item::Use(usage) => {
				let cfg = Cfg(&usage.attrs);
				let site = Site(usage, file);
				let leading = usage.leading_colon.is_some();
				let mut leaves = Vec::new();
				Leaves(&usage.tree, &mut Vec::new(), &mut leaves);
				for (segments, rename, glob) in leaves {
					let alias = match rename.as_deref() {
						Some("_") => None,
						Some(other) => Some(other.to_string()),
						None if glob => None,
						None => segments.last().cloned(),
					};
					imports.push(Inventory::Import {
						Segments:segments,
						Glob:glob,
						Alias:alias,
						Leading:leading,
						Cfg:cfg.clone(),
						Site:site.clone(),
					});
				}
			},
			syn::Item::ExternCrate(extern_crate) => {
				imports.push(Inventory::Import {
					Segments:vec![extern_crate.ident.to_string()],
					Glob:false,
					Alias:extern_crate.rename.as_ref().map(|(_, name)| name.to_string()),
					Leading:true,
					Cfg:Cfg(&extern_crate.attrs),
					Site:Site(extern_crate, file),
				});
			},
			other => {
				if let syn::Item::Macro(invocation) = other {
					if invocation.ident.is_none() {
						// `stateful!(..)` and friends define items no parser sees.
						generated = true;
					}
				}
				Define(other, &mut definitions, file);
				let mut collector = Collector { References:&mut references, File:file.to_path_buf() };
				syn::visit::Visit::visit_item(&mut collector, other);
			},
		}
	}

	if let Some(module) = inventory.Modules.get_mut(&key) {
		module.Declarations = declarations.clone();
		module.Definitions = definitions;
		module.Impls = impls;
		module.Imports = imports;
		module.References = references;
		module.Generated = generated;
	}

	for (name, cfg, body, site) in inline {
		let child = (key.0, key.1, Address(&key.2, &name));
		let child_directory = directory.join(&name);
		inventory.Modules.insert(
			child.clone(),
			Inventory::Module {
				Key:child.clone(),
				Directory:child_directory.clone(),
				File:file.to_path_buf(),
				Inline:true,
				Generated:false,
				Cfg:cfg,
				DeclaredAt:Some(site),
				Declarations:Vec::new(),
				Definitions:Vec::new(),
				Impls:0,
				Imports:Vec::new(),
				References:Vec::new(),
			},
		);
		Collect(inventory, child, &child_directory, file, &body);
	}

	for declaration in &declarations {
		let Some(child_file) = Graph::Traverse::ChildFile(directory, &declaration.Name, declaration.Path.as_deref())
		else {
			continue;
		};
		let child = (key.0, key.1, Address(&key.2, &declaration.Name));
		let child_directory =
			Graph::Traverse::ChildDirectory(directory, &declaration.Name, &child_file, declaration.Path.is_some());
		Walk(
			inventory,
			child,
			&child_directory,
			&child_file,
			Some(declaration.Site.clone()),
			declaration.Cfg.clone(),
		);
	}
}

/// Flatten a `use` tree into one path per binding.
fn Leaves(tree:&syn::UseTree, prefix:&mut Vec<String>, out:&mut Vec<(Vec<String>, Option<String>, bool)>) {
	match tree {
		syn::UseTree::Path(path) => {
			prefix.push(path.ident.to_string());
			Leaves(&path.tree, prefix, out);
			prefix.pop();
		},
		syn::UseTree::Name(name) => {
			let segment = name.ident.to_string();
			if segment == "self" && !prefix.is_empty() {
				out.push((prefix.clone(), None, false));
			} else {
				out.push((Address(prefix, &segment), None, false));
			}
		},
		syn::UseTree::Rename(rename) => {
			out.push((
				Address(prefix, &rename.ident.to_string()),
				Some(rename.rename.to_string()),
				false,
			));
		},
		syn::UseTree::Glob(_) => out.push((prefix.clone(), None, true)),
		syn::UseTree::Group(group) => {
			for tree in &group.items {
				Leaves(tree, prefix, out);
			}
		},
	}
}

/// Record the items a module defines. A struct's fields, an enum's variants and
/// a trait's required items are constituents of the item, not definitions.
fn Define(item:&syn::Item, definitions:&mut Vec<Inventory::Definition>, file:&Path) {
	let (name, kind, variants, test) = match item {
		syn::Item::Fn(item) => {
			(
				item.sig.ident.to_string(),
				Inventory::DefinitionKind::Fn,
				Vec::new(),
				TestCase(&item.attrs),
			)
		},
		syn::Item::Struct(item) => (item.ident.to_string(), Inventory::DefinitionKind::Struct, Vec::new(), false),
		syn::Item::Enum(item) => {
			(
				item.ident.to_string(),
				Inventory::DefinitionKind::Enum,
				item.variants.iter().map(|variant| variant.ident.to_string()).collect(),
				false,
			)
		},
		syn::Item::Trait(item) => (item.ident.to_string(), Inventory::DefinitionKind::Trait, Vec::new(), false),
		syn::Item::TraitAlias(item) => (item.ident.to_string(), Inventory::DefinitionKind::Type, Vec::new(), false),
		syn::Item::Const(item) => (item.ident.to_string(), Inventory::DefinitionKind::Const, Vec::new(), false),
		syn::Item::Static(item) => (item.ident.to_string(), Inventory::DefinitionKind::Static, Vec::new(), false),
		syn::Item::Type(item) => (item.ident.to_string(), Inventory::DefinitionKind::Type, Vec::new(), false),
		syn::Item::Union(item) => (item.ident.to_string(), Inventory::DefinitionKind::Union, Vec::new(), false),
		syn::Item::Macro(item) => {
			match &item.ident {
				Some(ident) => (ident.to_string(), Inventory::DefinitionKind::Macro, Vec::new(), false),
				None => return,
			}
		},
		syn::Item::ForeignMod(foreign) => {
			for item in &foreign.items {
				if let syn::ForeignItem::Fn(item) = item {
					definitions.push(Inventory::Definition {
						Name:item.sig.ident.to_string(),
						Kind:Inventory::DefinitionKind::Fn,
						Variants:Vec::new(),
						Test:false,
						Site:Site(item, file),
					});
				}
			}
			return;
		},
		_ => return,
	};
	// `const _: () = assert!(..)` is an assertion on its entry, not a definition.
	if name == "_" {
		return;
	}
	definitions.push(Inventory::Definition {
		Name:name,
		Kind:kind,
		Variants:variants,
		Test:test,
		Site:Site(item, file),
	});
}

/// True for a test case: `#[test]`, `#[tokio::test]`, `#[rstest]`, `#[test_case]`.
/// A test identifier is preserved for discovery and is not a definition.
fn TestCase(attributes:&[syn::Attribute]) -> bool {
	attributes.iter().any(|attribute| {
		attribute
			.path()
			.segments
			.last()
			.map(|segment| matches!(segment.ident.to_string().as_str(), "test" | "rstest" | "test_case"))
			.unwrap_or(false)
	})
}

/// Collect the fully-qualified paths a body uses. `use` items and attributes are
/// deliberately not descended into: a `use` path is checked as an import with its
/// own resolution rule, and an attribute's meta path (`cfg`, `derive`, `serde`)
/// is not a module path.
struct Collector<'a> {
	References:&'a mut Vec<Inventory::Reference>,
	File:PathBuf,
}

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {
	fn visit_item_use(&mut self, _:&'ast syn::ItemUse) {}

	fn visit_item_mod(&mut self, _:&'ast syn::ItemMod) {}

	fn visit_attribute(&mut self, _:&'ast syn::Attribute) {}

	fn visit_path(&mut self, path:&'ast syn::Path) {
		let segments:Vec<String> = path.segments.iter().map(|segment| segment.ident.to_string()).collect();
		let internal = match segments.first().map(String::as_str) {
			Some("crate") | Some("super") => true,
			// A bare `self` is the receiver, not a module.
			Some("self") => segments.len() > 1,
			_ => false,
		};
		if internal {
			self.References.push(Inventory::Reference {
				Segments:segments,
				Site:Inventory::Site { File:self.File.clone(), Line:path.span().start().line },
			});
		}
		syn::visit::visit_path(self, path);
	}
}

fn Address(prefix:&[String], segment:&str) -> Vec<String> {
	let mut address = prefix.to_vec();
	address.push(segment.to_string());
	address
}

fn Site<T:Spanned>(node:&T, file:&Path) -> Inventory::Site {
	Inventory::Site { File:file.to_path_buf(), Line:node.span().start().line }
}

/// The `#[cfg(..)]` expression written on an item, if any.
fn Cfg(attributes:&[syn::Attribute]) -> Option<String> {
	for attribute in attributes {
		if let syn::Meta::List(list) = &attribute.meta {
			if list.path.is_ident("cfg") {
				return Some(list.tokens.to_string());
			}
		}
	}
	None
}

/// The `#[path = "..."]` value written on a module, if any.
fn PathAttribute(attributes:&[syn::Attribute]) -> Option<String> {
	for attribute in attributes {
		if let syn::Meta::NameValue(named) = &attribute.meta {
			if named.path.is_ident("path") {
				if let syn::Expr::Lit(literal) = &named.value {
					if let syn::Lit::Str(string) = &literal.lit {
						return Some(string.value());
					}
				}
			}
		}
	}
	None
}
