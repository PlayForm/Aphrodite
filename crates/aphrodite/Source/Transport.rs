//! The CCR management surface: create, list, delete, reload, and the webhook
//! that announces a new entry.
//!
//! `/ccr/create` is split the way its own stage comments named it: decode the
//! body, build the store command, execute it, then render the outcome or the
//! rejection. Each stage is a value in and a value out, so the handler is a
//! sequence of decisions rather than a nest of early returns.
//!
//! `Compress` rewrites a Chat Completions response, `Marker` renders the marker
//! the model reads, and `Threshold` owns the compression defaults, the value
//! object and its resolver.
//!
//! Schema index: the namespace over these 30 child modules; no definition of its own.

pub mod Analysis;

pub mod Body {
	//! Request and response body plumbing.
	//!
	//! The body is where a proxy silently breaks: a cap enforced after the read has
	//! already buffered the memory it was meant to save, a stream classified as a
	//! buffer, a multibyte char split at a byte budget, a preview copied into an
	//! owned `String` for a formatter that takes a `&str`. Each concern gets its own
	//! leaf so none of them is edited by accident while touching another.
	//!
	//! The request body's delivery mode is not decided here - it is read off the
	//! single request interpretation (`Transport::Request::Semantics`), because a second
	//! predicate over the same bytes is how one body came to be classified two ways.

	pub mod Capped;
	pub mod Chars;
	pub mod TooLarge;
	pub mod Truncate;
}

pub mod Build {
	pub mod Command;
}

pub mod Cache {
	//! The LLM response cache: request identity, freshness, and the lookup verdict.
	//!
	//! Three separate questions with three separate answers, because conflating
	//! them is how a hit and a bypass came to look the same. `Identity` is what makes
	//! two requests the same cacheable request - a digest to index by and the
	//! canonical bytes that decide equality - and the LRU is keyed by it, so a hit is
	//! equality rather than a digest match. `Freshness` classifies an entry against a
	//! supplied clock and touches nothing. `Lookup` is the only place the LRU is
	//! mutated: `peek` to classify, `get` to promote, `pop` to evict, so the eviction
	//! order reflects what was actually served.

	pub mod Canonical;
	pub mod Entry;
	pub mod Freshness;
	pub mod Get;
	pub mod Hash;
	pub mod Identity;
	pub mod Lookup;
	pub mod Marker;
}

pub mod Command {
	pub mod Create;
}

pub mod Compress {
	//! Rewriting a Chat Completions response so oversized tool output becomes a
	//! retrievable marker.
	//!
	//! The pass is a decision per message (`Plan`) and an application of those
	//! decisions (`Apply`), and its result is a `Rewrite` per message - never a
	//! boolean beside a mutated body. That distinction is load-bearing: content can
	//! be stored without reducing the wire response (auto-expand, inline storage),
	//! and a `bool` could not say which had happened.

	pub mod Chat;
}

pub mod ContentType {
	//! The content families the proxy branches on.

	pub mod Family;
}

pub mod Create {
	//! `POST /ccr/create`: decode, command, execute, render.

	pub mod Rejection;
	pub mod Render;
	pub mod Request;
	pub mod Response;
}

pub mod Decode {
	pub mod Create;
}

pub mod Delete {
	pub mod CCR;
}

pub mod Execute {
	pub mod Create;
}

pub mod Format;

pub mod Guard;

pub mod Handle {
	//! The axum handlers the router mounts.

	pub mod Create;
	pub mod Health;
	pub mod Proxy;
}

pub mod List {
	pub mod CCR;
}

pub mod Log {
	//! Dev-mode logging, as a value.

	pub mod Dev;
}

pub mod Marker;

pub mod Measurement {
	//! Accounting, in two units that must not be added together.
	//!
	//! `Content` measures the stored content a rewrite replaced - the model's context
	//! shrinks by that much. `Encoded` measures the serialised HTTP body a cache hit
	//! avoided - bandwidth. A hit and a rewrite both "save bytes" in ordinary speech
	//! and in neither of these units, which is why they are separate values feeding
	//! separate counters rather than one number that describes neither.

	pub mod Content;
	pub mod Encoded;
	pub mod Estimate;
}

pub mod Metadata;

pub mod Notification {
	//! The webhook that announces a new CCR entry.
	//!
	//! Four stages, because each one can fail differently: `Event` is the wire
	//! payload, `Build` decides whether this create announces itself at all,
	//! `Schedule` puts the delivery on the task tracker so shutdown waits for it, and
	//! `Deliver` performs the POST and reports one of two outcomes.

	pub mod Build;
	pub mod Deliver;
	pub mod Event;
	pub mod Outcome;
	pub mod Schedule;
}

pub mod Outcome {
	pub mod Create;
}

pub mod Relay {
	//! The tool-relay surface: the wire types and the handler that consumes
	//! them.
	//!
	//! Relay is the only bidirectional path in the proxy - Hermes asks the proxy to
	//! run a tool against its own CCR state. Request, response and handler are
	//! separate leaves because the two structs are a wire contract and the handler
	//! is free to change.

	pub mod Execute;
	pub mod Handle;
	pub mod Request;
	pub mod Response;
}

pub mod Reload {
	pub mod Configuration;
}

pub mod Request {
	//! One interpretation of an inbound request, taken once.
	//!
	//! The proxy used to ask two different questions about the same bytes: a
	//! substring scan picked the HTTP client and a JSON parse picked the cache
	//! policy, so one body could be classified two ways (D3). `Semantics` is now
	//! the single answer, produced from the parsed body, and every later stage
	//! consumes it rather than re-reading the request.

	pub mod Body;
	pub mod Cacheability;
	pub mod Context;
	pub mod Delivery;
	pub mod Route;
	pub mod Semantics;
}

pub mod Secret;

pub mod State;

pub mod Storage {
	//! Storing content, and the evidence that it landed.
	//!
	//! The store used to answer with a `bool`, and every caller that ignored it -
	//! or inverted it - could ship a marker whose hash resolves to nothing, which
	//! is permanent loss of content the client never received. A marker may now
	//! only be built from `Evidence`, which carries the hash and the content whose
	//! storage was checked and can be produced only here.
	//!
	//! What evidence does NOT promise: the entry can be evicted, TTL-expired or
	//! removed a moment later. It says the write was accepted and the content is
	//! readable now, not that it will be readable when the model retrieves it.

	pub mod Evidence;
	pub mod Put;
	pub mod Store;
	pub mod Target;
}

pub mod Threshold;

pub mod Upstream {
	//! Upstream request/response plumbing: what the upstream said, how its body is
	//! delivered, and the byte-level helpers both interpreters share.

	pub mod Body;
	pub mod Head;
	pub mod Headers;
	pub mod Media;
}

#[cfg(test)]
pub(crate) mod Test;
