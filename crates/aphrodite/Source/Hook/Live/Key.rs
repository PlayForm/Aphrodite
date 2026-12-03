//! Inline-store keys for a live container.
//!
//! Both keys are derived from the content hash, so a container is reachable from
//! the marker alone: the retrieve path never needs a second index to find the
//! envelope or a chunk. `Meta` addresses the metadata envelope, `Chunk`
//! addresses one numbered chunk.
//!
//! Schema index: the namespace over these 2 child modules; no definition of its own.

pub mod Chunk;
pub mod Meta;
