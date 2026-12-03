//! Bootstrap install path: `aphrodite setup`, the one-shot after
//! `cargo install aphrodite`.
//!
//! Setup resolves the Hermes home and the runtime home, installs the binary and both
//! dylibs, writes `aphrodite.toml`, the `plugin.yaml` manifest, the `__init__.py`
//! loader and the `BINARY_VERSION` pin, then registers the plugin with Hermes. It is
//! the only writer of an installed layout, so a silent failure here does not fail
//! setup - it leaves a Hermes runtime that starts, registers, and then cannot load its
//! dylib or its loader, and the symptom appears in the gateway on a later run.
//!
//! The work is grouped by what it touches, and by when:
//!
//! - `Plan/` decides what will happen - both homes, the catalog-install boundary, the
//!   ordered step list - and writes nothing;
//! - `Execute/` performs that list and returns a report of what completed;
//! - `Artifact/` is the download pipeline as four values: staged, verified, prepared,
//!   published, in that order and not any other;
//! - `Register/` runs the registration command and returns an outcome value;
//! - `Verify/` checks prerequisites and hashes the artifact;
//! - `Dylib/` locates, downloads and checksums the shared libraries;
//! - `Write/` writes every installed file, the two `include_str!` templates included;
//! - `MacOS/` applies the Gatekeeper-safe treatment to each artifact copy on macOS.
//!
//! `Run::Entry::Fn` and `Launch::Fn` are the only items anything outside
//! `Setup/` names, and both modules are `pub` because the binary - a separate
//! crate target - calls them. The rest of the tree is `pub(crate)`: it is
//! structure, not surface.
//!
//! Schema index: the namespace over these 12 child modules; no definition of its own.

pub(crate) mod Artifact {
	//! Downloading a release asset into a staging path.
	//!
	//! The pipeline is `Stage` -> `Verify` -> `Prepare` -> `Publish`, one value per
	//! step. Nothing is published before it is verified, and nothing is verified at the
	//! destination: the staged file is a sibling of its destination with a `.partial`
	//! suffix, so the last step is a rename on one filesystem.

	pub mod Prepare;
	pub mod Prepared;
	pub mod Publish;
	pub mod Published;
	pub mod Stage;
	pub mod Staged;
	pub mod Verify;
	pub mod Verified;
}

pub(crate) mod Audit {
	//! Comparing a preserved configuration against the shipped spec.

	pub(crate) mod Keys;
}

mod Dylib {
	//! Locating and installing the shared libraries setup ships.
	//!
	//! The Hermes plugin loads `libaphrodite_hermes`; the core `libaphrodite` exists
	//! for external embedders and is best-effort. `Copy/` owns the search-and-install
	//! pass, `Download` fetches a missing asset from the matching GitHub release,
	//! `Checksum` proves the fetched bytes against `SHA256SUMS-<triple>.txt`, and
	//! `TargetTriple` names the asset.
	//!
	//! The split is not cosmetic: the strategies have different failure rules. A
	//! locally absent core dylib is skipped with a warning, an absent Hermes dylib is
	//! fatal, and an unverifiable download is refused either way.

	pub mod Checksum;
	pub mod Copy;
	pub mod Download;
	pub mod TargetTriple;
}

pub(crate) mod Execute;
pub mod Launch;
#[cfg(target_os = "macos")]
mod MacOS;
pub(crate) mod Plan;
pub(crate) mod Register;
pub mod Run {
	//! The setup run: its entry point and the context it threads.
	//!
	//! `Entry/` decides the order of the install steps and is the only place that
	//! does; `Context/` holds the two resolved homes plus the binary's identity.
	//! The order is the contract - homes before any write, prerequisites before any
	//! write at all, artifacts before the loader, registration last - so it lives in
	//! one function rather than being spread across the leaves.
	//!
	//! There is no setup-specific error enum: every step fails with `anyhow::Error`
	//! whose context names the operation and the path, command or input that failed.
	//! No caller ever branched on a setup failure kind - `Boot::Fn::Fn` prints the
	//! chain and exits - so a variant hierarchy would have been an unread taxonomy.

	pub mod Context;
	pub mod Entry;
}

mod Verify {
	//! Prerequisite checks that run before setup writes anything.
	//!
	//! `Hermes/` proves the `hermes` CLI is on `PATH` and answering; `SelfHash/`
	//! records the BLAKE3 of the binary being installed so the user can identify the
	//! artifact afterwards. Both are read-only - nothing here creates, moves or
	//! rewrites a file - so a check that fails leaves the previous install untouched
	//! and a check that is skipped cannot leave a half-written one.

	pub mod Hermes;
	pub mod SelfHash;
}

mod Write {
	//! Every file `aphrodite setup` installs.
	//!
	//! Two leaves are `include_str!` constants - the `aphrodite.toml` template and the
	//! Hermes `__init__.py` loader - so a cargo-installed binary carries its install
	//! payload and needs no source checkout at run time. The rest write one artifact
	//! each into the directory that owns it: configuration and the version pin into the
	//! runtime home, the loader and manifest into the hooks-only Hermes plugin
	//! directory.
	//!
	//! Overwrite policy is per file and deliberately not uniform: the manifest, the
	//! loader and the version pin are generated code and are always refreshed, the
	//! binary is always replaced, and only `aphrodite.toml` is preserved unless
	//! `--force`. Getting that backwards either freezes a stale loader against a new
	//! dylib or silently discards the user's configuration.
	//!
	//! Registration is not here: it is an outcome rather than a file write, so it lives
	//! in `Setup::Register`.

	pub mod BinaryName;
	pub mod BinaryVersion;
	pub mod ConfigurationTemplate;
	pub mod InitPy;
	pub(crate) mod Marker;
	pub mod Permissions;
	pub mod PluginShim;
	pub mod PluginYAML;
}

#[cfg(test)]
mod Test {
	//! Tests for the setup install payload.
	//!
	//! Two areas, split by what they read. `PluginShim/` pins what the embedded
	//! `__init__.py` loader must contain and that the embedded copy has not drifted
	//! from the live plugin; `Checksum/` exercises the download checksum against a
	//! real release. The shim tests are hermetic, the checksum test touches the
	//! network and is `#[ignore]`d so the default suite stays offline.

	pub mod Checksum;
	pub mod PluginShim;
}
