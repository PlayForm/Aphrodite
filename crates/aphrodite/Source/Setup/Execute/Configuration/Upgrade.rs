//! Adding the spec keys an installed configuration is missing.
//!
//! Implementation detail: `Copy` (private helper) used only by `Fn`.

use std::{fs, path::Path};

use anyhow::Context;
use toml_edit::DocumentMut;

use crate::Setup::{
	Audit::Keys::Difference,
	Execute::Configuration::Backup::Fn as Backup,
	Write::{ConfigurationTemplate::Const as Template, Permissions::Fn as SecurePerms},
};

/// Bring an installed `aphrodite.toml` up to the shipped spec without touching a
/// single value the operator set.
///
/// Setup preserves the file - the ports, the upstream and the tuning are the
/// operator's - so before this existed a release that added a key upgraded the
/// binary and left the document behind, silently. `--force` was the only way to
/// close the gap and it throws the tuning away. This is the middle path: each
/// missing key is copied out of the template *with its annotation*, every line
/// the operator already has is kept byte for byte (the document is edited, not
/// re-rendered), and the file is backed up first when anything changes.
///
/// It only adds. A key the operator deleted on purpose comes back, because the
/// spec says the document has it; a value they changed never does.
///
/// A document that does not parse is not repaired here: the loader owns that
/// failure and says so on the next start, and rewriting a file setup could not
/// read is how tuning gets destroyed.
pub(crate) fn Fn(Directory:&Path, Path:&Path) -> anyhow::Result<()> {
	let Existing = fs::read_to_string(Path).with_context(|| format!("read the configuration {}", Path.display()))?;
	let Missing = Difference::Fn(Template, &Existing);

	match Missing.is_empty() {
		true => println!("config kept: {} - matches the shipped spec", Path.display()),
		false => {
			let Spec = Template
				.parse::<DocumentMut>()
				.context("parse the shipped configuration template")?;
			let mut Document = Existing
				.parse::<DocumentMut>()
				.with_context(|| format!("parse the configuration {} as TOML", Path.display()))?;

			let (Added, Skipped) = Missing.iter().fold(
				(Vec::<&String>::new(), Vec::<&String>::new()),
				|(mut Added, mut Skipped), Key| {
					match Copy(&Spec, &mut Document, Key) {
						true => Added.push(Key),
						false => Skipped.push(Key),
					}

					(Added, Skipped)
				},
			);

			Backup(Path, Directory)?;

			fs::write(Path, Document.to_string())
				.with_context(|| format!("write the configuration {}", Path.display()))?;

			SecurePerms(Path, 0o600)?;

			println!(
				"config upgraded: {} (+{} spec key(s): {})",
				Path.display(),
				Added.len(),
				Added.iter().map(|Key| Key.as_str()).collect::<Vec<_>>().join(", ")
			);

			Skipped.iter().for_each(|Key| {
				crate::Runtime::Logging::Stderr::Fn(&format!(
					"warning: `{Key}` was not added - its section is not a table in this file"
				));
			});
		},
	}

	Ok(())
}

/// Copy one spec key out of the template and into the document.
///
/// A missing section is copied whole, header annotation included: inserting a
/// bare table would give the operator a block of keys with nothing explaining
/// them. A key whose section exists but is not a table cannot be inserted
/// without overwriting what is there, so it is reported instead - `false`.
fn Copy(Spec:&DocumentMut, Document:&mut DocumentMut, Key:&str) -> bool {
	match Key.split_once('.') {
		Some((Section, Leaf)) => {
			match Document.get_mut(Section) {
				Some(Target) => {
					Spec.get(Section)
						.and_then(|Source| Source.get(Leaf))
						.cloned()
						.map(|Item| {
							Target
								.as_table_mut()
								.map(|Table| Table.insert(Leaf, Item).is_some())
								.unwrap_or(false)
						})
						.unwrap_or(false)
				},
				None => {
					Spec.get(Section)
						.cloned()
						.map(|Item| Document.insert(Section, Item).is_some())
						.unwrap_or(false)
				},
			}
		},
		None => {
			Spec.get(Key)
				.cloned()
				.map(|Item| Document.insert(Key, Item).is_some())
				.unwrap_or(false)
		},
	}
}
