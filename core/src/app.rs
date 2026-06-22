use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::stack::Stack;
use crate::template::CloudFormationTemplate;

/// Root of the construct tree.
#[derive(Debug)]
pub struct App {
    stacks: Vec<Stack>,
    outdir: PathBuf,
}

/// Options for synthesizing templates.
#[derive(Debug, Clone)]
pub struct SynthOptions<'a> {
    pub outdir: &'a Path,
    pub pretty: bool,
}

impl<'a> SynthOptions<'a> {
    pub fn new(outdir: &'a Path) -> Self {
        Self {
            outdir,
            pretty: true,
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            stacks: Vec::new(),
            outdir: output_dir_from_env(),
        }
    }

    pub fn with_outdir(mut self, outdir: impl Into<PathBuf>) -> Self {
        self.outdir = outdir.into();
        self
    }

    pub fn stacks(&self) -> &[Stack] {
        &self.stacks
    }

    pub(crate) fn push_stack(&mut self, id: impl Into<String>) -> &mut Stack {
        self.stacks.push(Stack::internal_new(id));
        self.stacks.last_mut().expect("stack just pushed")
    }

    /// Synthesize all stacks to the app's default output directory (`cdk.out`).
    pub fn synth(&self) -> Result<()> {
        let pretty = !minify_from_env();
        self.synth_with(SynthOptions {
            outdir: &self.outdir,
            pretty,
        })
    }

    /// Synthesize all stacks to `outdir`.
    pub fn synth_to(&self, outdir: impl AsRef<Path>) -> Result<()> {
        self.synth_with(SynthOptions::new(outdir.as_ref()))
    }

    /// Synthesize all stacks using explicit options.
    pub fn synth_with(&self, options: SynthOptions<'_>) -> Result<()> {
        fs::create_dir_all(options.outdir).with_context(|| {
            format!(
                "failed to create synthesis output directory {}",
                options.outdir.display()
            )
        })?;

        if self.stacks.is_empty() {
            anyhow::bail!("app contains no stacks; create at least one Stack before synthesizing");
        }

        for stack in &self.stacks {
            let template = stack.synthesize();
            let path = options
                .outdir
                .join(format!("{}.template.json", stack.id()));
            write_template(&path, &template, options.pretty)?;
        }

        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Output directory from `CDK_OUTDIR`, defaulting to `cdk.out`.
pub fn output_dir_from_env() -> PathBuf {
    std::env::var("CDK_OUTDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("cdk.out"))
}

fn minify_from_env() -> bool {
    std::env::var("CDK_MINIFY")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn write_template(path: &Path, template: &CloudFormationTemplate, pretty: bool) -> Result<()> {
    let json = if pretty {
        serde_json::to_string_pretty(template).context("failed to serialize CloudFormation template")?
    } else {
        serde_json::to_string(template).context("failed to serialize CloudFormation template")?
    };

    fs::write(path, json)
        .with_context(|| format!("failed to write CloudFormation template to {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CfnResource;

    #[test]
    fn synth_writes_stack_template() {
        let mut app = App::new();
        let stack = Stack::new(&mut app, "TestStack");
        CfnResource::new(
            stack,
            "MyBucket",
            "AWS::S3::Bucket",
            serde_json::json!({ "BucketName": "demo" }),
        );

        let outdir = tempfile::tempdir().unwrap();
        app.synth_to(outdir.path()).unwrap();

        let template_path = outdir.path().join("TestStack.template.json");
        let contents = fs::read_to_string(template_path).unwrap();
        assert!(contents.contains("\"Type\": \"AWS::S3::Bucket\""));
        assert!(contents.contains("\"BucketName\": \"demo\""));
    }

    #[test]
    fn synth_infers_depends_on_from_get_att() {
        use crate::cfn;

        let mut app = App::new();
        let stack = Stack::new(&mut app, "TestStack");
        CfnResource::new(
            stack,
            "MyRole",
            "AWS::IAM::Role",
            serde_json::json!({ "AssumeRolePolicyDocument": {} }),
        );
        CfnResource::new(
            stack,
            "MyFunction",
            "AWS::Lambda::Function",
            serde_json::json!({
                "Handler": "index.handler",
                "Role": cfn::get_att("MyRole", "Arn")
            }),
        );

        let outdir = tempfile::tempdir().unwrap();
        app.synth_to(outdir.path()).unwrap();

        let contents = fs::read_to_string(outdir.path().join("TestStack.template.json")).unwrap();
        assert!(contents.contains("\"DependsOn\": [\n        \"MyRole\"\n      ]")
            || contents.contains("\"DependsOn\": [\"MyRole\"]"));
    }

    #[test]
    fn synth_emits_depends_on() {
        let mut app = App::new();
        let stack = Stack::new(&mut app, "TestStack");
        let role = CfnResource::new(
            stack,
            "MyRole",
            "AWS::IAM::Role",
            serde_json::json!({ "AssumeRolePolicyDocument": {} }),
        );
        let function = CfnResource::new(
            stack,
            "MyFunction",
            "AWS::Lambda::Function",
            serde_json::json!({ "Handler": "index.handler", "Role": "placeholder" }),
        );
        function.add_dependency(stack, &role);

        let outdir = tempfile::tempdir().unwrap();
        app.synth_to(outdir.path()).unwrap();

        let contents = fs::read_to_string(outdir.path().join("TestStack.template.json")).unwrap();
        assert!(contents.contains("\"DependsOn\": [\n        \"MyRole\"\n      ]")
            || contents.contains("\"DependsOn\": [\"MyRole\"]"));
    }
}
