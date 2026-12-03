//! Comparing the shipped spec against an installed configuration.
//!
//! Implementation detail: `Flat` (private helper) used only by `Fn`.

/// Keys the spec declares and the existing document does not.
pub(crate) fn Fn(Spec:&str, Existing:&str) -> Vec<String> {
	let Present:Vec<String> = Flat(Existing);

	Flat(Spec).into_iter().filter(|Key| !Present.contains(Key)).collect()
}

/// Every key of a document as a dotted path, one level deep.
///
/// One level is the whole surface this needs: `[compression]`, `[previews]`,
/// `[prompts]` and `[flow]` hold scalars, and the two-level form is what makes
/// `compression.code_multiplier` a name the operator can search for.
fn Flat(Document:&str) -> Vec<String> {
	let Table = match Document.parse::<toml::Table>() {
		Ok(Table) => Table,
		Err(_) => return Vec::new(),
	};

	Table
		.into_iter()
		.flat_map(|(Name, Value)| {
			match Value {
				toml::Value::Table(Inner) => {
					Inner.into_iter().map(|(Key, _)| format!("{Name}.{Key}")).collect::<Vec<_>>()
				},
				_ => vec![Name],
			}
		})
		.collect()
}
