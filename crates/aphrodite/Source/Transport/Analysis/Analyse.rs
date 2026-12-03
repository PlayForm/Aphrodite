//! Analyse content once, for every renderer downstream.

use crate::Transport::Analysis::{Classify::Fn as ClassifyContent, Struct as ContentAnalysis};

/// Classify `Content` and count its lines, once.
pub(crate) fn Fn(Content:&str) -> ContentAnalysis<'_> { ContentAnalysis::New(Content, ClassifyContent(Content)) }
