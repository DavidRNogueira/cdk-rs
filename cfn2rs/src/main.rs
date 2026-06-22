use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

use cfn2rs::{generate, GenerateOptions, ResourceSpecification};

#[derive(Parser)]
#[command(
    name = "cfn2rs",
    version,
    about = "Generate Rust L1 CDK constructs from the CloudFormation resource specification"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Download the CloudFormation resource specification for a region.
    Download {
        /// AWS region (default: us-east-1)
        #[arg(long, default_value = "us-east-1")]
        region: String,

        /// Output file path
        #[arg(short, long)]
        output: PathBuf,
    },

    /// Generate Rust L1 constructs from a CloudFormation resource specification.
    Generate {
        /// Path to CloudFormationResourceSpecification.json
        #[arg(short, long)]
        spec: PathBuf,

        /// Output directory for the generated `cdk-l1` crate
        #[arg(short, long)]
        output: PathBuf,

        /// Comma-separated list of services to generate (e.g. S3,EC2). Default: all.
        #[arg(long, default_value = "")]
        services: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Download { region, output } => {
            let json = cfn2rs::spec::download_specification(&region)?;
            std::fs::write(&output, json)?;
            eprintln!(
                "Downloaded CloudFormation specification for {region} to {}",
                output.display()
            );
        }
        Commands::Generate {
            spec,
            output,
            services,
        } => {
            let specification = ResourceSpecification::from_json_file(&spec)?;
            eprintln!(
                "Loaded CloudFormation specification v{} ({} resources, {} property types)",
                specification.version,
                specification.resource_types.len(),
                specification.property_types.len()
            );

            let options = GenerateOptions { services };
            generate(&specification, &output, &options)?;
            eprintln!("Generated L1 constructs at {}", output.display());
        }
    }

    Ok(())
}
