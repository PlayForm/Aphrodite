//! `/retrieve` endpoint - resolve CCR markers to original content.
//!
//! Retrieval is the other half of the compression contract: a marker is only
//! worth emitting if the bytes behind it can be handed back exactly. That is
//! why `Page/` never reconstructs a full document through `lines()`/`join()`
//! and why `Handle/` resolves the inline store before the CCR backend - the
//! returned body has to hash back to the marker's own hash.
//!
//! The tree follows the request's own path: `Request` and `Response` are the
//! wire shapes, `Source/` is where the content is read from, `Live/` reassembles
//! a live container (envelope in `Container`, reassembly in `Lookup`, progress
//! in `Advance`), `Filter` narrows by query, `Page/` turns the requested mode
//! into a window and renders it, `Progress` is the live-container progress
//! carried back on the response, and `Handle/` is the one function that runs them
//! in order.
//!
//! This facade declares the tree and nothing else. A consumer names the leaf
//! (`Session::Retrieve::Handle::Fn`), so the file that defines an item is the only
//! place it is defined and there is exactly one way to spell it.
//!
//! Schema index: the namespace over these 9 child modules; no definition of its own.

pub mod Filter;
pub mod Handle;

pub mod Live {
	//! Live-container retrieval: the stored envelope, its reassembly and its progress.
	//!
	//! A live container is not a second store - it is the inline store's naming
	//! convention read back (`Hook::Live::Key::Meta::Fn::Fn` for the envelope,
	//! `Hook::Live::Key::Chunk::Fn::Fn` per chunk), so `Container` is the
	//! envelope's shape, `Lookup` reassembles content from it, and `Advance`
	//! reports and persists how much of it a retrieve has delivered.
	//!
	//! `Advance` is separate from `Lookup` because it is the only half that writes:
	//! reassembly is a pure read of the chunks, while progress moves the envelope
	//! forward and must degrade rather than fail the request.
	pub mod Advance;
	pub mod Container;
	pub mod Lookup;
}

pub mod Page;
pub mod Progress;
pub mod Request;
pub mod Response;
pub mod Source;

#[cfg(test)]
mod Test {
	//! The `/retrieve` battery, split by the area each case pins: the handler's
	//! argument normalisation and failure shapes, the line-window arithmetic, the
	//! query filter, and the live-container progression.
	mod Filter;
	mod Handler;
	mod Live;
	mod Page;
}
