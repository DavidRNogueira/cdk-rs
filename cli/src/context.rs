use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::config::CdkConfig;

/// Resolved CLI context for a CDK project directory.
#[derive(Debug, Clone)]
pub struct CliContext {
    pub project_dir: PathBuf,
    pub config: CdkConfig,
}

impl CliContext {
    pub fn load(project_dir: &Path) -> Result<Self> {
        let project_dir = project_dir
            .canonicalize()
            .with_context(|| format!("failed to resolve project directory {}", project_dir.display()))?;
        let config = CdkConfig::load(&project_dir)?;
        Ok(Self { project_dir, config })
    }

    pub fn output_dir(&self) -> PathBuf {
        self.project_dir.join(&self.config.output)
    }
}
