//! Offline converter for an export of Gradle's resolved release artifacts.
//! See docs/ownership.md. This example does not run Gradle or execute reports.
mod convert;

use anyhow::{Context, Result};
use clap::Parser;
use std::{
    fs::File,
    io::{self, Write},
    path::PathBuf,
};

/// Pair each APK or AAB with the JSON report from the corresponding build.
#[derive(Parser)]
struct Options {
    #[arg(required=true,num_args=2..=6,value_names=["ARTIFACT","GRADLE_REPORT"])]
    inputs: Vec<PathBuf>,
    /// Create a new UTF-8 file. Defaults to stdout.
    #[arg(long)]
    out: Option<PathBuf>,
}

fn main() -> Result<()> {
    let options = Options::parse();
    let output = convert::convert(&options.inputs)?;
    if let Some(dest) = options.out {
        File::create_new(dest)
            .context("Cannot create map. Choose a new file")?
            .write_all(&output)?;
    } else {
        io::stdout().lock().write_all(&output)?;
    }
    Ok(())
}
