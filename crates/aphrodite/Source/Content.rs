//! Content: content-type detection and the honest preview string for compressed
//! CCR content.
//!
//! Used by both the proxy binary and the `aphrodite-hermes` bridge crate. The tree is a
//! reverse taxonomy: `Preview/` holds one arm per content type, `Detect/` one shape vote
//! per type, `Line/` the per-line predicates both sides share, `Text/` the `&str`
//! utilities, and the entry points (`Type/`, `State/`, `Input/`, `Language/`)
//! sit beside them.
//!
//! Six of the arms are built as `Parse` then `Summary` then `Render`: a parser turns a line
//! into a domain record, a summary owns the tallies and the bounded collections, and a
//! renderer owns truncation, collection layout and the wire word. A recogniser therefore
//! cannot own a budget or a format, and a format change cannot move a line between arms.
//!
//! The preview the model sees must be the FINAL, honest representation of the stored
//! payload. That rule is why the tree is split this finely: a detector and the arm that
//! renders its verdict have to agree, and they can only be kept in agreement if the
//! predicates they share have one definition each.
//!
//! Code structure extraction is one machine inside this context: `Recognize/` holds one
//! recogniser per declaration shape (`Recognize/<Shape>/<Language>`), and its entry renders
//! each admitted declaration through `Render/Declaration` under one `Budget`, one `Policy`
//! and one `Scan`. It is a product surface: a stored code blob is previewed as
//! `[code_rust:3fns 2structs]`, and that line is produced there. A signature that overruns
//! the budget silently drops the categories behind it, so the priority order in `Policy` is
//! load-bearing: Rust pays for functions, then structs, then traits, then impls out of one
//! budget, and a file with many functions therefore reports no traits at all rather than a
//! fraction of each.

pub mod Budget {
	//! The preview budget: a total and a running remainder.

	pub mod Remainder;
	pub mod Total;
}

pub mod Class {
	//! One build-log line's class.

	pub mod Build;
}

pub mod Classify {
	//! Classify one build-log line.

	pub mod Build;
}

pub mod Compress;

pub mod Declaration;

pub mod Detect {
	//! Detection entry points, one file per content shape.
	//!
	//! Two questions are asked of content before it is previewed: what does the
	//! vendored classifier think it is, and does Aphrodite recognise a shape the
	//! classifier flattened. They are separate calls because they have separate
	//! authority - the classifier is a first opinion, the semantic detector is an
	//! override.
	//!
	//! A detector answers one question - does this content have this shape - and the
	//! order of the chain in `SemanticType` is the priority contract. Keeping each
	//! shape in its own file is what lets that order be read as a list. A detector is
	//! not a builder: it never renders, and it never sees the preview.

	pub mod Build;
	pub mod Code;
	pub mod CSV;
	pub mod Diff;
	pub mod Git;
	pub mod GitLog;
	pub mod Grep;
	pub mod JSON;
	pub mod Log;
	pub mod Ls;
	pub mod Markdown;
	pub mod Search;
	pub mod SemanticType;
	pub mod Table;
	pub mod Terminal;
	pub mod Test;
	pub mod Type;
	pub mod XML;
	pub mod YAML;
}

pub mod Format {
	//! Byte-safe truncation and signature rendering, shared by the language leaves.
	//!
	//! Every string cut here comes from arbitrary UTF-8 source, so a raw slice at a
	//! byte offset can panic on a codepoint boundary; every cut goes through `Floor`
	//! first. `Cap` is the line cap, `Parameters` is the list cap and `Signature` is
	//! the plain form of a line - the two budget decisions kept apart because a
	//! caller may need one without the other, and one place that measures a finished
	//! line so the boundary cannot be spelled two ways.

	pub mod Cap;
	pub mod Floor;
	pub mod Parameters;
	pub mod Signature;
}

pub mod Hint {
	//! The per-segment error hint.

	pub mod Error;
	pub mod Signal;
	pub mod Truncate;
}

pub mod Input;
#[cfg(feature = "proxy")]
pub mod Language;
pub mod Limit;

pub mod Line {
	//! Per-line predicates shared by the preview detectors and builders.
	//!
	//! A preview arm and the detector that routes to it must agree about what a
	//! line is; if they do not, content is classified as one shape and rendered as
	//! another. Each predicate therefore lives here exactly once and both sides
	//! call it. The families are grouped by what they read - code, errors,
	//! failures, git status, grep hits, lint issues, markdown, paths, test output,
	//! warnings, YAML keys - and a family holding more than one predicate is a
	//! directory of one-predicate leaves.

	pub mod Code {
		//! Code-shape line predicates.
		//!
		//! Source code is recognised by a small number of unmistakable lines - a
		//! function signature, a type declaration, an include - and by a larger number
		//! of statement lines that only vote. The detector needs both grades: one
		//! strong line is enough to call content code, while statements are counted.
		//! Splitting the two grades is the whole point of this module; a single
		//! "looks like code" predicate would either miss plain scripts or claim prose.

		pub mod FromImport;
		pub mod FunctionSignature;
		pub mod IncludeDirective;
		pub mod LetAssignment;
		pub mod Strong;
		pub mod TypeDeclaration;
		pub mod UseStatement;
		pub mod Vote;
	}

	pub mod Error;
	pub mod Failure;

	pub mod Git {
		//! Git-status line predicate.

		pub mod Status;
	}

	pub mod Grep {
		//! grep/ripgrep hit-line predicates.
		//!
		//! A grep hit is `path:line:match`. Two predicates read that shape: the grep
		//! arm needs a file-ish path, the search arm does not. They share the split, so
		//! the split lives once here - two copies would drift and one arm would start
		//! counting lines the other rejects.

		mod SplitPath;

		pub mod Hit;
		pub mod Search;
	}

	pub mod Lint;

	pub mod Markdown {
		//! Markdown line predicates: heading lines and the structure that is not one.
		//!
		//! Both are prefix tests over one line, kept apart because a document is counted by
		//! its headings while its remaining structure is counted as the lines between them.

		pub mod Heading;
		pub mod Structure;
	}

	pub mod Path;

	pub mod Test {
		//! Test-output line predicates.
		//!
		//! Cargo, pytest and jest all describe a run as a header, a stream of result
		//! lines, and a summary count. The test arm reports all three, so each shape
		//! gets its own predicate here rather than one overloaded matcher.

		pub mod NumberAfter;
		pub mod NumberBefore;
		pub mod Result;
		pub mod Running;
	}

	pub mod Warning;
	pub mod YAMLKey;
}

pub mod Marked {
	//! The two halves of the marker rewrite: writing a marked command and reading
	//! its marked output back apart.
	//!
	//! They live together because they are one format seen from both ends - the
	//! string `Command.rs` emits is exactly what `Output.rs` parses, so a change
	//! to either is a change to both.

	pub mod Command;
	pub mod Output;
}

pub mod Maximum {
	//! The two width caps on a rendered signature.
	//!
	//! A signature is capped twice: the parameter list inside the parentheses, and the
	//! whole line once it is joined. Both are `Const` leaves because both are one number
	//! that a caller must not re-spell - the directory names which cap is which, so the
	//! leaf only has to say "constant".

	pub mod Parameters;
	pub mod Signature;
}

pub mod Name;

pub mod Outcome;

pub mod Parse {
	//! Per-shape line parsers - the first stage of every rewritten builder.
	//!
	//! A parser reads the text a tool printed and produces a domain record per line (or,
	//! for the two shapes whose aggregation is inseparable from their recognition, the
	//! summary value directly). It never truncates for display, never lays out a
	//! collection and never names a wire category: those are the renderer's job, which is
	//! what lets the acceptance rule and the output shape change independently.

	pub mod Classify {
		//! Classify one git-log line into the event the record machine reads.

		pub mod GitLog;
	}

	pub mod Event {
		//! The classified line the git-log record machine consumes.

		pub mod GitLog;
	}

	pub mod Flush {
		//! Close the open git-log record.

		pub mod GitLog;
	}

	pub mod Git;
	pub mod GitLog;

	pub mod Grep {
		//! The grep acceptance rule over `path:line:` output.

		pub mod Search;
	}

	pub mod Keep {
		//! Which listing lines are entries at all.

		pub mod Listing;
	}

	pub mod Kind {
		//! What one listing entry is.

		pub mod Listing;
	}

	pub mod Listing;
	pub mod Markdown;

	pub mod Plain {
		//! The plain acceptance rule over `path:line:` output.

		pub mod Search;
	}

	pub mod Record {
		//! One record per content shape, recognised line by line.

		pub mod Git;
		pub mod Listing;
		pub mod Markdown;
	}

	pub mod State {
		//! Where the git-log record machine is.

		pub mod GitLog;
	}

	pub mod Transition {
		//! Advance the git-log record machine by one event.

		pub mod GitLog;
	}
}

pub mod Policy {
	//! Which categories a language has, and in what order they are paid for.

	pub mod Category;
	pub mod Order;
}

pub mod Prepared;

pub mod Preview {
	//! Preview arms, one file per content type.
	//!
	//! The preview the model sees is the final, honest representation of the stored payload,
	//! so each arm is a product surface in its own right: it promises what it will surface
	//! about a type and must not promise more. The entry point resolves a type and applies the
	//! length budget; the dispatch table maps a type to an arm. Neither belongs in this
	//! facade, which only declares the arms.
	//!
	//! Six arms - `Git`, `GitLog`, `Grep`, `Search`, `Ls`, `Markdown` - are now a two-line
	//! composition of a parser and a renderer under `Content::Parse` and `Content::Render`.
	//! Each of them used to mix line recognition, aggregation, truncation and final formatting
	//! in one function, so none of the four could be changed without the others. The remaining
	//! arms are still single functions; the same split reaches them as their recognition rules
	//! grow.

	pub mod Build;
	pub mod Code;
	pub mod CSV;
	pub mod Diff;
	pub mod Dispatch;
	pub mod Entry;
	pub mod Error;
	pub mod Generic;
	pub mod Git;
	pub mod GitLog;
	pub mod Grep;
	pub mod HTML;
	pub mod JSON;
	pub mod Lint;
	pub mod Log;
	pub mod Ls;
	pub mod Markdown;
	pub mod More;
	pub mod Search;
	pub mod Table;
	pub mod Terminal;

	pub mod Test {
		//! Test-output preview arm, split into the three summary shapes it reads.
		//!
		//! A test run is described by three counts and by the name of the first failure, and the
		//! counts can come from three different summary shapes: cargo's `test result:` lines,
		//! pytest's `N passed, M failed` lines, or a bare log of `test name ... ok` lines. Each
		//! shape is its own parser here because they are genuinely different acceptance rules, and
		//! the entry point tries them in that order - the first shape that finds a tally wins, and a
		//! later one never runs once an earlier one has answered.

		pub mod Bare;
		pub mod Cargo;
		pub mod Duration;
		pub mod Entry;
		pub mod Failure;
		pub mod Pytest;
		pub mod Totals;
	}

	pub mod XML;
	pub mod YAML;
}

pub mod Recognize;

pub mod Record {
	//! The record each parser produces: one file per content shape.
	//!
	//! A parser recognises a line and hands back one of these; a summary aggregates them
	//! and a renderer lays them out. They live outside `Parse` because the same record is
	//! read by a summary and a renderer as well as by the parser that produced it, and
	//! the two `path:line:` arms share one record between two different acceptance rules.

	pub mod Git;
	pub mod GitLog;
	pub mod Listing;
	pub mod Markdown;
	pub mod Search;
}

pub mod Reduce {
	//! The Stage-2 reducers, one directory per content family.
	//!
	//! Each family is independent: a change to the diff summary cannot move a JSON key list, and a
	//! new family is a new directory plus one registry line. The families are grouped by what the
	//! content IS, not by which reducer happens to be reused for a second type - the registry is what
	//! maps several CCR types onto one family.

	pub mod Build;
	pub mod Code;
	pub mod Diff;
	pub mod JSON;
	pub mod Sample;
}

pub mod Reducer;
pub mod Reduction;
pub mod Registry;

pub mod Render {
	//! The final stage: a summary value in, the preview string out.
	//!
	//! A renderer owns exactly the decisions that are presentation - how many characters a
	//! field may occupy, how a collection is joined, which wire word names the arm - and
	//! owns no recognition at all. That split is what makes the acceptance rule and the
	//! output shape change independently: a renderer edit can never move a line from one arm
	//! to another.

	pub mod Cap;
	pub mod Declaration;
	pub mod Git;
	pub mod GitLog;
	pub mod Listing;
	pub mod Markdown;
	pub mod Search;
}

pub mod Scan;

pub mod Segment;

pub mod Split;

pub mod State {
	//! Process-wide preview length cap.
	//!
	//! `State::Maximum::Value` is a process-wide knob: the binary sets it after loading
	//! configuration, the proxy re-sets it on hot reload, and the Hermes bridge applies
	//! it at dylib init. It therefore lives in one atomic and not in a per-caller
	//! struct, so every path sees the same cap. The cap is not advisory - the entry
	//! point enforces it on every arm.

	pub mod Get;
	#[cfg(test)]
	pub mod Guard;
	pub mod Maximum;
	pub mod Set;
}

pub mod Summary {
	//! The value a parser produces and a renderer consumes.
	//!
	//! A summary is a domain aggregate, not a formatted string: it owns the tallies, the
	//! bounded collections and the ordering rules, and it exposes them through accessors
	//! so the renderer cannot re-derive them differently. Truncation for display lives in
	//! `Render`, which is why a summary holds whole subjects and whole paths.

	pub mod Git;
	pub mod GitLog;
	pub mod Listing;
	pub mod Markdown;
	pub mod Search;
	pub mod Structure;
}

#[cfg(test)]
pub mod Test {
	//! Test battery for stage-2 compression, split by area.
	//!
	//! `Compress.rs` covers the three gates on the public entry point;
	//! `Reduce.rs` covers the reducers themselves. The split follows the module
	//! tree so a failing gate and a failing reducer never share a file.

	mod Compress;
	mod Reduce;
	mod Split;
}

pub mod Text {
	//! `&str` utilities shared by the preview detectors and builders.
	//!
	//! Each leaf answers one question about a piece of text that several preview
	//! arms need to ask - is this line structural noise, how many items precede
	//! this keyword, how should an over-long line be sampled. Keeping them here
	//! means a detector and the builder that renders its verdict cannot disagree
	//! about what counts as a match.

	pub mod EnvelopeJSON;
	pub mod FirstMeaningful;

	pub mod NumberBefore {
		//! Integer-preceding-keyword parse.
		//!
		//! Counts in tool output are written as `<number> <keyword>` - `220 passed`,
		//! `3 failed`, `12 files`. Recovering the number means reading backwards from
		//! the keyword to the digit run in front of it. This module owns both readings:
		//! an exact match, and a case-insensitive one. It is not a tokenizer and it
		//! does not validate that the keyword is a count word - the caller chooses the
		//! keyword, so a wrong keyword yields 0 rather than a wrong number.

		pub mod Casefold;
		pub mod Exact;
	}

	pub mod SampleLong;
}

pub mod Type;
