use std::fs;
use std::process::Command;

use anyhow::{bail, Context, Result};
use clap::Args;

use crate::context::CliContext;

#[derive(Args, Debug)]
pub struct SynthArgs {
    /// Override the app command from cdk.json
    #[arg(long)]
    pub app: Option<String>,

    /// Output directory for synthesized templates
    #[arg(short, long)]
    pub output: Option<std::path::PathBuf>,

    /// Emit templates as compact JSON
    #[arg(long)]
    pub minify: bool,
}

pub fn run(ctx: &CliContext, args: SynthArgs) -> Result<()> {
    let app_command = args
        .app
        .as_deref()
        .unwrap_or(ctx.config.app.as_str());
    let output_dir = args
        .output
        .clone()
        .unwrap_or_else(|| ctx.output_dir());

    fs::create_dir_all(&output_dir).with_context(|| {
        format!(
            "failed to create output directory {}",
            output_dir.display()
        )
    })?;

    eprintln!("Running app: {app_command}");
    eprintln!("Output directory: {}", output_dir.display());

    let status = Command::new("sh")
        .arg("-c")
        .arg(app_command)
        .current_dir(&ctx.project_dir)
        .env("CDK_OUTDIR", &output_dir)
        .env(
            "CDK_MINIFY",
            if args.minify { "1" } else { "0" },
        )
        .status()
        .context("failed to execute app command")?;

    if !status.success() {
        bail!("app command exited with status {status}");
    }

    let templates = list_templates(&output_dir)?;
    if templates.is_empty() {
        bail!(
            "app command succeeded but no *.template.json files were found in {}",
            output_dir.display()
        );
    }

    println!("Successfully synthesized {} stack(s):", templates.len());
    for template in templates {
        println!("  {}", template.display());
    }

    Ok(())
}

fn list_templates(output_dir: &std::path::Path) -> Result<Vec<std::path::PathBuf>> {
    if !output_dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut templates: Vec<_> = fs::read_dir(output_dir)
        .with_context(|| format!("failed to read output directory {}", output_dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "json")
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(".template.json"))
        })
        .collect();

    templates.sort();
    Ok(templates)
}
