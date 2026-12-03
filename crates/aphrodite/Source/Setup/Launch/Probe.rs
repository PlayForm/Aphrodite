//! Whether something is already listening on a loopback port.

use std::{
	net::{SocketAddr, TcpStream},
	time::Duration,
};

/// A TCP connection attempt against `127.0.0.1:Port`.
///
/// A refused connection is the only answer that matters here: an accepting
/// socket means a proxy (or something else) already owns the port, and spawning
/// a second listener would only produce a `failed to bind` line in its log.
///
/// It is a probe, not a health check - it says a listener exists, not that it is
/// an Aphrodite proxy, and the caller words its message accordingly.
pub(crate) fn Fn(Port:u16) -> bool {
	TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], Port)), Duration::from_millis(250)).is_ok()
}
