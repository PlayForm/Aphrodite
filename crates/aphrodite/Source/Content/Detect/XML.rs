//! HTML versus XML shape detection.
//!
//! Both shapes are tag documents, and the dedicated HTML arm extracts a `<title>` that XML does
//! not have, so the detector has to separate them. It is the only detector in the chain that
//! answers with a type rather than a yes or no, which is why the answer is a value with three
//! cases instead of two booleans that would admit an unreachable fourth.
//!
//! `Fn` is that answer in the chain's vocabulary; the classification it reads and the document
//! kind that classification returns live in `Classify` and `Document`.

pub mod Classify;
pub mod Document;

use crate::Content::Detect::XML::{Classify::Fn as Classify, Document::Enum as Document};
use crate::Content::Input::Struct as Input;

/// Classify a tag document as `html`, `xml`, or nothing.
///
/// The two type strings are the chain's own vocabulary, so the mapping from the document value
/// happens here and nowhere else. It is not a second classifier: every decision is made by
/// `Classify`.
pub(crate) fn Fn(Inp:&Input<'_>) -> Option<&'static str> {
	match Classify(Inp) {
		Document::Html => Some("html"),
		Document::Xml => Some("xml"),
		Document::Neither => None,
	}
}
