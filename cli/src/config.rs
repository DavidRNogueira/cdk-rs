use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct CdkConfig {
    /// Shell command that synthesizes the app (must exit 0 on success).
    pub app: String,
    #[serde(default = "default_output")]
    pub output: String,
}

fn default_output() -> String {
    "cdk.out".to_string()
}

impl CdkConfig {
    pub fn load(project_dir: &Path) -> Result<Self> {
        let path = project_dir.join("cdk.json");
        let contents = std::fs::read_to_string(&path)
            .with_context(|| format!("missing cdk.json in {}", project_dir.display()))?;
        serde_json::from_str(&contents)
            .with_context(|| format!("failed to parse {}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_cdk_json() {
        let json = r#"{ "app": "cargo run -p hello-cdk --" }"#;
        let config: CdkConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.app, "cargo run -p hello-cdk --");
        assert_eq!(config.output, "cdk.out");
    }
}
