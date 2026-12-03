//! The marker file that records the plugin directory as setup's own.

pub(crate) mod Record;

/// Name of the file `aphrodite setup` leaves in the plugin directory.
///
/// The loader is the only thing setup writes into the Hermes home, and by path
/// alone the directory it writes into is indistinguishable from a catalog
/// install placed by `download.sh`. Without this marker a second `setup` run
/// classifies its own install as catalog and silently stops refreshing the
/// loader - an upgrade that leaves a shim older than the dylib, which is exactly
/// the failure the refresh policy exists to prevent.
///
/// It is a name, not a path: the marker always sits beside the loader it
/// describes, so the two can never disagree about which directory is setup's.
pub(crate) const Const:&str = ".aphrodite-setup";
