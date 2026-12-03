//! Two independent definitions in one file, with no `Implementation detail:`
//! line: the violation the audit exists to report. `Const` is the file's
//! canonical export; `Helper` is the legacy semantic-named sibling that should
//! have had its own file.

pub const Const:usize = 5;

pub fn Helper() -> usize { Const }
