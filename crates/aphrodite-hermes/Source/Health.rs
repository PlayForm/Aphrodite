//! Proxy liveness and the build stamp: the port pair, the TCP probe the
//! stats/health paths use, and which image answered.
//!
//! Schema index: the namespace over these 4 child modules; no definition of its own.

pub mod Build;
pub mod Port;
pub mod Proxy;

#[cfg(test)]
mod Test {
	//! Probes for the proxy port pair, its liveness probe, and the build stamp.

	mod Build;
	mod Port;
}
