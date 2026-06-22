mod commands;
mod config;
mod context;

use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::context::CliContext;

#[derive(Parser)]
#[command(
    name = "cdk",
    version,
    about = "AWS CDK for Rust — synthesize CloudFormation templates"
)]
struct Cli {
    /// Path to the project directory containing `cdk.json`
    #[arg(long, global = true, default_value = ".")]
    directory: std::path::PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Synthesize CloudFormation template(s) by running the app command
    Synth(commands::synth::SynthArgs),
    /// List synthesized stack templates in the output directory
    List(commands::list::ListArgs),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let ctx = CliContext::load(&cli.directory)?;

    match cli.command {
        Commands::Synth(args) => commands::synth::run(&ctx, args),
        Commands::List(args) => commands::list::run(&ctx, args),
    }
}
