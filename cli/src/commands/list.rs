use std::fs;

use anyhow::{Context, Result};
use clap::Args;

use crate::context::CliContext;

#[derive(Args, Debug)]
pub struct ListArgs {
    /// Output directory to inspect (defaults to cdk.json `output`)
    #[arg(short, long)]
    pub output: Option<std::path::PathBuf>,
}

pub fn run(ctx: &CliContext, args: ListArgs) -> Result<()> {
    let output_dir = args
        .output
        .clone()
        .unwrap_or_else(|| ctx.output_dir());

    if !output_dir.is_dir() {
        println!("No synthesized stacks found ({} does not exist).", output_dir.display());
        println!("Run `cdk synth` to synthesize templates.");
        return Ok(());
    }

    let mut stacks: Vec<_> = fs::read_dir(&output_dir)
        .with_context(|| format!("failed to read {}", output_dir.display()))?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?.to_string();
            let stack = name.strip_suffix(".template.json")?.to_string();
            Some((stack, path))
        })
        .collect();

    stacks.sort_by(|a, b| a.0.cmp(&b.0));

    if stacks.is_empty() {
        println!("No synthesized stacks found in {}.", output_dir.display());
        println!("Run `cdk synth` to synthesize templates.");
        return Ok(());
    }

    println!("Stacks in {}:", output_dir.display());
    for (stack, path) in stacks {
        println!("  {stack}  ({})", path.display());
    }

    Ok(())
}
