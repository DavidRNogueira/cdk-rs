mod naming;
mod render;
mod service;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::spec::ResourceSpecification;

pub use service::GenerateOptions;

/// Generate a `cdk-l1` Rust library crate from a CloudFormation resource specification.
pub fn generate(spec: &ResourceSpecification, output_dir: &Path, options: &GenerateOptions) -> Result<()> {
    fs::create_dir_all(output_dir)
        .with_context(|| format!("failed to create output directory {}", output_dir.display()))?;

    let src_dir = output_dir.join("src");
    let services_dir = src_dir.join("services");
    fs::create_dir_all(&services_dir)
        .with_context(|| format!("failed to create services directory {}", services_dir.display()))?;

    let services = spec.services();
    let service_filter = options.service_filter();

    let mut generated_services = Vec::new();
    for (service_name, bundle) in &services {
        if !service_filter.is_empty() && !service_filter.contains(service_name) {
            continue;
        }
        if bundle.resources.is_empty() {
            continue;
        }

        let property_types = spec.property_types_for_service(bundle);
        let file_name = naming::service_module_name(service_name);
        let contents = service::render_service_module(
            spec,
            service_name,
            bundle,
            &property_types,
            &spec.version,
        );
        let path = services_dir.join(format!("{file_name}.rs"));
        fs::write(&path, contents)
            .with_context(|| format!("failed to write generated service module {}", path.display()))?;
        generated_services.push((service_name.clone(), file_name));
    }

    generated_services.sort_by(|a, b| a.0.cmp(&b.0));

    let lib_rs = render::render_lib_rs(&generated_services, &spec.version);
    fs::write(src_dir.join("lib.rs"), lib_rs).context("failed to write lib.rs")?;

    let cargo_toml = render::render_cargo_toml();
    fs::write(output_dir.join("Cargo.toml"), cargo_toml).context("failed to write Cargo.toml")?;

    let readme = render::render_readme(&spec.version, generated_services.len());
    fs::write(output_dir.join("README.md"), readme).context("failed to write README.md")?;

    Ok(())
}

impl GenerateOptions {
    pub fn service_filter(&self) -> BTreeSet<String> {
        self.services
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect()
    }
}
