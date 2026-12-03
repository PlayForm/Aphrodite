//! One recogniser per declaration shape.
//!
//! A recogniser answers one question - "is this line a declaration of my shape, and if so what are its
//! parts" - and returns a `Declaration`. It owns no budget, no truncation and no category key, which is
//! what keeps the four languages from drifting apart on any of the three.
//!
//! The structure-preview entry point.
//!
//! Owns the one budget a preview gets and the category order it is spent in. Both belong here rather
//! than in a language leaf: the budget has to be created once per preview so the languages cannot each
//! claim their own, and the order is the policy's, not a recogniser's.

use std::collections::HashMap;

use crate::Content::{
	Budget::{Remainder::Struct as Budget, Total::Const as Floor},
	Policy::Order::Fn as Categories,
	Scan::Fn as Scan,
};
use crate::Content::Recognize::Language::Fn as AutoDetect;
use crate::Content::Summary::Structure::Struct as Summary;

pub mod Arrow {
	pub mod JS;
}

pub mod Class {
	pub mod JS;
	pub mod Python;
}

pub mod Function {
	pub mod Go;
	pub mod JS;
	pub mod Python;
	pub mod Rust;
}

pub mod Impl {
	pub mod Rust;
}

pub mod Language;
pub mod Recognizer;

pub mod Struct {
	pub mod Rust;
}

#[cfg(test)]
mod Test {
	//! Test battery for the structure extractor, split by the area it pins.
	//!
	//! The split follows what each file proves: `Detect` that a language is recognised
	//! from content alone, one file per language that its declarations are read and
	//! truncated the way the marker assumes, `Format` that a multi-byte cut cannot panic
	//! the preview path, and `Budget` that a large file is capped rather than flooding the
	//! marker. A failure names the invariant that broke without needing the line number.

	mod Budget;
	mod Detect;
	mod Format;
	mod Go;
	mod JS;
	mod Python;
	mod Rust;
}

pub mod Trait {
	pub mod Rust;
}

pub mod Type {
	pub mod Go;
}

/// Extract code structure from source content, as category to signature lines.
///
/// A non-empty `Language` is trusted as given; an empty one means "ask `Language`", which is what the
/// preview builder passes for a blob whose type was never recorded. Only categories that produced at
/// least one line appear in the map (`fns`, `structs`, `classes`, `types`, `traits`, `impls`, depending
/// on the language), so an absent key means "none found" rather than "not asked for".
///
/// It is not a parser and it does not verify that the content really is the language it was told: an
/// unrecognised tag yields an empty map rather than an error, because a preview with no structure is a
/// degraded marker, not a failure of the compression that produced it. The budget is created here and
/// shared by every category of the call, so the tail categories of a long file are dropped once it is
/// spent.
pub fn Fn(Content:&str, Language:&str) -> HashMap<String, Vec<String>> {
	let Tag = match Language.is_empty().then(|| AutoDetect(Content)) {
		Some(Tag) => Tag,
		None => Language.to_string(),
	};

	let mut Budget = Budget::new(Floor);
	let mut Summary = Summary::new();

	Categories(&Tag).iter().for_each(|Category| {
		let Lines = Scan(Content, &mut Budget, Category.Recognize);

		Summary.Push(Category.Key, Lines);
	});

	Summary.IntoMap()
}
