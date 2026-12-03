//! Plain text: the line count, and the fallback for every unclassified type.

use crate::Transport::Analysis::Struct as ContentAnalysis;
use crate::Transport::Metadata::Field::Struct as MetadataField;

/// The one fact every text payload has.
pub(crate) fn Fn(Analysis:&ContentAnalysis<'_>) -> Vec<MetadataField> {
	vec![MetadataField::New("ln", Analysis.Lines().to_string())]
}
