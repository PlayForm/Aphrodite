//! What happened to one directive file.
//!
//! Five filesystem facts collapse into three outcomes, and the collapse is the
//! point: a file is written, or it is already correct, or it was left alone AND
//! the operator has to be told why (user-modified content wins, or an I/O error).
//! The write path used to push into three `Vec`s from four `match` arms, which
//! made "which list did this file land in, and did it warn?" a question about
//! control flow rather than about the file.

/// The outcome of provisioning one directive file.
pub(crate) enum Enum {
	/// The file was missing and the embedded bytes are now on disk.
	Written(String),
	/// A byte-identical file was already there: nothing to do, nothing to say.
	Skipped(String),
	/// The file was left alone and the operator must know why.
	///
	/// `File` goes in the report's `skipped` array and `Message` in `warnings` -
	/// the two are carried together because an outcome that names a skipped file
	/// without its reason is exactly the silent failure this value prevents.
	Warned { File:String, Message:String },
}
