//! Writing `aphrodite.toml` from the embedded template, or upgrading the copy
//! that is already installed.
//!
//! Implementation detail: `Write` (private helper) used only by `Fn`.

pub mod Backup;
pub mod Existing;
pub mod Upgrade;

use std::fs;

use anyhow::Context;

use crate::{
	Configuration::CLI::Setup::Struct as SetupArgs,
	Setup::{
		Run::Context::Struct as SetupContext,
		Write::{ConfigurationTemplate::Const as ConfigurationTemplate, Permissions::Fn as SecurePerms},
	},
};

/// Put `aphrodite.toml` in place: write it when there is none, replace it under
/// `--force`, and otherwise add the spec keys the operator's copy is missing.
///
/// The file is the one artifact that carries the operator's values - ports,
/// upstream, tuning - so it is never rewritten behind their back. `--force` is the
/// explicit replacement (and backs the old copy up first); the ordinary re-run
/// takes the additive path, because a release that adds a key must not require
/// discarding everything the operator set to receive it.
pub(crate) fn Fn(Context:&SetupContext, Args:&SetupArgs) -> anyhow::Result<()> {
	let ConfigurationPath = Context.AphroditeDirectory.join("aphrodite.toml");

	match (Args.Force, Existing::Fn(&ConfigurationPath)) {
		(false, Some(Installed)) => Upgrade::Fn(&Context.AphroditeDirectory, &Installed),
		_ => Write(Context, Args),
	}
}

/// Write the configuration template, substituting the operator's values.
///
/// Reaching this with a file already on disk means `--force` asked for it, and the
/// existing copy is backed up before it is replaced.
///
/// Only the four placeholders the template declares are substituted. `api_url` and
/// `model` come from the command line and the environment, never from a write into
/// the document's other keys.
fn Write(Context:&SetupContext, Args:&SetupArgs) -> anyhow::Result<()> {
	let ConfigurationPath = Context.AphroditeDirectory.join("aphrodite.toml");

	Existing::Fn(&ConfigurationPath)
		.map(|Installed| Backup::Fn(&Installed, &Context.AphroditeDirectory))
		.transpose()?;

	let Configuration = ConfigurationTemplate
		.replace("{api_url}", &Args.URL)
		.replace("{model}", &Args.Model)
		.replace("{cache_port}", &Args.Cache.to_string())
		.replace("{token_port}", &Args.Token.to_string());

	println!("writing config -> {}", ConfigurationPath.display());

	fs::write(&ConfigurationPath, &Configuration)
		.with_context(|| format!("write the configuration {}", ConfigurationPath.display()))?;

	SecurePerms(&ConfigurationPath, 0o600)?;

	Ok(())
}
