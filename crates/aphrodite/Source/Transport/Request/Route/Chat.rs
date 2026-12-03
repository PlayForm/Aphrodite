//! The Chat Completions route's own path literal.
//!
//! It lives under the route it names rather than among the compression
//! defaults, because it is a route fact and nothing about it is a threshold.
//!
//! `POST /v1/chat/completions` - the one path the compression pass understands.

/// The Chat Completions endpoint path, leading slash included: the OpenAI wire
/// contract, so it is a literal and not a configuration key. `Transport::Request::Route`
/// normalises both sides with `trim_start_matches('/')` before comparing, so a
/// path arriving without the leading slash still classifies as this route.
pub(crate) const Const:&str = "/v1/chat/completions";
