//! Resolve a `use` path or a fully-qualified body path against the inventory.
//!
//! Resolution is purely syntactic: it walks declared modules and declared items.
//! It does not expand macros, evaluate `cfg`, or resolve traits, so a path it
//! cannot see is reported as *unresolved* rather than as wrong - the compiler
//! remains the final authority.

use crate::Inventory;

/// What a path resolved to.
pub(crate) enum Outcome {
	Resolved,
	/// The first segment names something outside this crate. The audit checks
	/// only that the crate is a declared dependency; it cannot see inside it.
	External {
		Crate:String,
	},
	Unknown {
		Segment:String,
		Position:usize,
	},
}

/// The namespace a binding occupies, which decides whether two names collide.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Namespace {
	Type,
	Value,
	Macro,
}

/// What the last segment named.
enum Step {
	Module,
	Item(Inventory::DefinitionKind),
}

enum Failure {
	External(String),
	Unknown { Segment:String, Position:usize },
}

/// Resolve `segments` from the module `key`.
pub(crate) fn Fn(inventory:&Inventory::Struct, key:&Inventory::ModuleKey, segments:&[String]) -> Outcome {
	match Walk(inventory, key, segments) {
		Ok(_) => Outcome::Resolved,
		Err(Failure::External(krate)) => Outcome::External { Crate:krate },
		Err(Failure::Unknown { Segment, Position }) => Outcome::Unknown { Segment, Position },
	}
}

/// The namespace of the binding `segments` names, when the inventory can tell.
pub(crate) fn NamespaceOf(
	inventory:&Inventory::Struct,
	key:&Inventory::ModuleKey,
	segments:&[String],
) -> Option<Namespace> {
	match Walk(inventory, key, segments) {
		Ok(Step::Module) => Some(Namespace::Type),
		Ok(Step::Item(kind)) => {
			Some(match kind {
				Inventory::DefinitionKind::Const
				| Inventory::DefinitionKind::Static
				| Inventory::DefinitionKind::Fn => Namespace::Value,
				Inventory::DefinitionKind::Macro => Namespace::Macro,
				_ => Namespace::Type,
			})
		},
		Err(_) => None,
	}
}

fn Walk(inventory:&Inventory::Struct, key:&Inventory::ModuleKey, segments:&[String]) -> Result<Step, Failure> {
	let Some(first) = segments.first() else {
		return Ok(Step::Module);
	};
	let mut index;
	let mut current:Inventory::Address;
	match first.as_str() {
		"crate" => {
			current = Vec::new();
			index = 1;
		},
		"self" => {
			current = key.2.clone();
			index = 1;
		},
		"super" => {
			current = key.2.clone();
			index = 0;
			while index < segments.len() && segments[index] == "super" {
				if current.pop().is_none() {
					return Err(Failure::Unknown { Segment:"super".to_string(), Position:index });
				}
				index += 1;
			}
		},
		other => return Err(Failure::External(other.to_string())),
	}

	// A module file declared by more than one target (a lib root and a bin root
	// can both declare `Boot`) is compiled twice; a `crate::` path in it means
	// either root. Resolve against the sibling target before calling it unknown.
	let primary = WalkIn(inventory, key, segments, &current, index);
	match primary {
		Ok(step) => return Ok(step),
		Err(Failure::External(krate)) => return Err(Failure::External(krate)),
		Err(Failure::Unknown { .. }) => {},
	}
	let Some(file) = inventory.Modules.get(key).map(|module| module.File.clone()) else {
		return primary;
	};
	for (other, module) in &inventory.Modules {
		if other.0 != key.0 || module.File != file || other.1 == key.1 {
			continue;
		}
		if let Ok(step) = WalkIn(inventory, other, segments, &other.2, index) {
			return Ok(step);
		}
	}
	primary
}

fn WalkIn(
	inventory:&Inventory::Struct,
	key:&Inventory::ModuleKey,
	segments:&[String],
	current:&Inventory::Address,
	mut index:usize,
) -> Result<Step, Failure> {
	let mut current = current.clone();
	while index < segments.len() {
		let last = index + 1 == segments.len();
		let segment = &segments[index];
		let mut child = current.clone();
		child.push(segment.clone());
		if inventory.Modules.contains_key(&(key.0, key.1, child.clone())) {
			current = child;
			index += 1;
			if last {
				return Ok(Step::Module);
			}
			continue;
		}
		let definition = inventory
			.Modules
			.get(&(key.0, key.1, current.clone()))
			.and_then(|module| module.Definitions.iter().find(|item| &item.Name == segment));
		if let Some(definition) = definition {
			if last {
				return Ok(Step::Item(definition.Kind));
			}
			// `Enum::Variant` is the one item whose children the inventory knows.
			if definition.Kind == Inventory::DefinitionKind::Enum && index + 2 == segments.len() {
				return if definition.Variants.iter().any(|variant| variant == &segments[index + 1]) {
					Ok(Step::Item(Inventory::DefinitionKind::Enum))
				} else {
					Err(Failure::Unknown { Segment:segments[index + 1].clone(), Position:index + 1 })
				};
			}
			// Any other type's remaining segments name associated items
			// (`Struct::new`, `Enum::Variant`), which a syntax parser cannot
			// enumerate: an impl block is not an address.
			if matches!(
				definition.Kind,
				Inventory::DefinitionKind::Struct
					| Inventory::DefinitionKind::Union
					| Inventory::DefinitionKind::Trait
					| Inventory::DefinitionKind::Type
			) {
				return Ok(Step::Item(definition.Kind));
			}
		}
		// A module that invokes a macro at item level may define this name
		// (`stateful!(.. AphroditeCompress, ..)`); the tool cannot see it, and
		// the compiler is the authority.
		if inventory
			.Modules
			.get(&(key.0, key.1, current.clone()))
			.map(|module| module.Generated)
			.unwrap_or(false)
		{
			return Ok(Step::Item(Inventory::DefinitionKind::Fn));
		}
		return Err(Failure::Unknown { Segment:segment.clone(), Position:index });
	}
	Ok(Step::Module)
}
