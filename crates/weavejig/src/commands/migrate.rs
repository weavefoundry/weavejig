//! `weavejig migrate`.

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use clap::Args;
use weavejig::migrate;

use super::EXIT_OK;

#[derive(Args)]
pub struct MigrateArgs {
    /// Checkstyle configurations (`checkstyle.xml`) and PMD rulesets to convert into one file
    #[arg(required = true)]
    files: Vec<PathBuf>,

    /// Write the configuration to this file instead of standard output
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Replace the output file if it exists
    #[arg(long, requires = "output")]
    force: bool,

    /// A property the configurations refer to as `${NAME}`, as the build sets it for Checkstyle; may be given several times
    #[arg(long = "property", value_name = "NAME=VALUE")]
    properties: Vec<String>,
}

pub fn run(args: MigrateArgs) -> Result<u8> {
    let mut inputs = Vec::with_capacity(args.files.len());
    for path in &args.files {
        inputs.push((path.clone(), super::read(path)?));
    }
    let mut properties = Vec::with_capacity(args.properties.len());
    for property in &args.properties {
        let Some((name, value)) = property.split_once('=') else {
            anyhow::bail!("`--property {property}` should be `NAME=VALUE`");
        };
        properties.push((name.trim().to_string(), value.to_string()));
    }
    let migration =
        migrate::migrate_with(&inputs, &properties, &|path| fs::read_to_string(path).ok())?;
    match &args.output {
        Some(output) => {
            if output.exists() && !args.force {
                anyhow::bail!("{} exists; pass `--force` to replace it", output.display());
            }
            super::write(output, &migration.toml)?;
            eprintln!("Wrote {}.", output.display());
        }
        None => super::print(&migration.toml)?,
    }
    // What did not carry over goes to standard error, so that the
    // configuration on standard output can be redirected to a file.
    for note in &migration.notes {
        eprintln!("note: {note}");
    }
    Ok(EXIT_OK)
}
