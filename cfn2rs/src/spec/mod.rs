mod types;

pub use types::*;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};

/// Parsed CloudFormation resource specification.
#[derive(Debug, Clone)]
pub struct ResourceSpecification {
    pub version: String,
    pub resource_types: BTreeMap<String, ResourceTypeDefinition>,
    pub property_types: BTreeMap<String, PropertyTypeDefinition>,
}

impl ResourceSpecification {
    pub fn from_json_str(json: &str) -> Result<Self> {
        let raw: RawSpecification =
            serde_json::from_str(json).context("failed to parse CloudFormation specification JSON")?;

        Ok(Self {
            version: raw.resource_specification_version,
            resource_types: raw.resource_types,
            property_types: raw.property_types,
        })
    }

    pub fn from_json_file(path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read specification from {}", path.display()))?;
        Self::from_json_str(&json)
    }

    /// Group resource and property types by AWS service name (e.g. `S3`, `EC2`).
    pub fn services(&self) -> BTreeMap<String, ServiceBundle> {
        let mut services: BTreeMap<String, ServiceBundle> = BTreeMap::new();

        for (fqn, resource) in &self.resource_types {
            let service = parse_service_name(fqn);
            services
                .entry(service)
                .or_default()
                .resources
                .insert(fqn.clone(), resource.clone());
        }

        for (fqn, property) in &self.property_types {
            if fqn == "Tag" {
                continue;
            }
            let service = property_type_service_name(fqn);
            if let Some(service) = service {
                services
                    .entry(service)
                    .or_default()
                    .property_types
                    .insert(fqn.clone(), property.clone());
            }
        }

        services
    }

    /// Resolve a property type reference from a resource context.
    pub fn resolve_property_type(
        &self,
        resource_fqn: &str,
        type_name: &str,
    ) -> Option<String> {
        let candidates = property_type_candidates(resource_fqn, type_name);
        candidates
            .into_iter()
            .find(|candidate| self.property_types.contains_key(candidate))
    }

    /// Collect property types reachable from a service's resources (including `Tag`).
    pub fn property_types_for_service(
        &self,
        bundle: &ServiceBundle,
    ) -> BTreeMap<String, PropertyTypeDefinition> {
        let mut needed = BTreeSet::new();

        for (resource_fqn, resource) in &bundle.resources {
            for prop in resource.properties.values() {
                self.collect_type_refs(resource_fqn, prop, &mut needed);
            }
        }

        let mut result = BTreeMap::new();
        for fqn in needed {
            if let Some(def) = self.property_types.get(&fqn) {
                result.insert(fqn, def.clone());
            }
        }
        result
    }

    fn collect_type_refs(
        &self,
        resource_fqn: &str,
        prop: &PropertyDefinition,
        needed: &mut BTreeSet<String>,
    ) {
        match prop.kind() {
            PropertyKind::Complex { type_name } => {
                self.insert_resolved_type(resource_fqn, &type_name, needed);
            }
            PropertyKind::List { item_type, .. } => {
                if let Some(item_type) = item_type {
                    self.insert_resolved_type(resource_fqn, &item_type, needed);
                }
            }
            PropertyKind::Map { value_type, .. } => {
                if let Some(value_type) = value_type {
                    self.insert_resolved_type(resource_fqn, &value_type, needed);
                }
            }
            PropertyKind::Primitive(_) => {}
        }
    }

    fn insert_resolved_type(
        &self,
        resource_fqn: &str,
        type_name: &str,
        needed: &mut BTreeSet<String>,
    ) {
        let Some(fqn) = self.resolve_property_type(resource_fqn, type_name) else {
            return;
        };
        if !needed.insert(fqn.clone()) {
            return;
        }

        let context = property_type_resource_context(&fqn);
        if let Some(def) = self.property_types.get(&fqn) {
            for prop in def.properties.values() {
                self.collect_type_refs(context, prop, needed);
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ServiceBundle {
    pub resources: BTreeMap<String, ResourceTypeDefinition>,
    pub property_types: BTreeMap<String, PropertyTypeDefinition>,
}

fn parse_service_name(resource_fqn: &str) -> String {
    resource_fqn
        .split("::")
        .nth(1)
        .unwrap_or("Unknown")
        .to_string()
}

fn property_type_service_name(property_fqn: &str) -> Option<String> {
    if property_fqn == "Tag" {
        return None;
    }
    let head = property_fqn.split('.').next()?;
    Some(parse_service_name(head))
}

fn property_type_candidates(resource_fqn: &str, type_name: &str) -> Vec<String> {
    vec![
        format!("{resource_fqn}.{type_name}"),
        type_name.to_string(),
    ]
}

fn property_type_resource_context(property_fqn: &str) -> &str {
    property_fqn.split('.').next().unwrap_or(property_fqn)
}

/// Region URLs for the CloudFormation resource specification (gzip JSON).
pub fn specification_url(region: &str) -> Option<&'static str> {
    match region {
        "us-east-1" => Some(
            "https://d1uauaxba7bl26.cloudfront.net/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        "us-east-2" => Some(
            "https://dnwj8swjjbsbt.cloudfront.net/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        "us-west-1" => Some(
            "https://s3-us-west-1.amazonaws.com/cf-templates-us-west-1-prod/quickstarts/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        "us-west-2" => Some(
            "https://s3-us-west-2.amazonaws.com/cf-templates-us-west-2-prod/quickstarts/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        "eu-west-1" => Some(
            "https://d2d0mfeg15f5j5.cloudfront.net/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        "eu-central-1" => Some(
            "https://d1fzfkfwi5zxjy.cloudfront.net/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        "ap-southeast-1" => Some(
            "https://d2stg8d246z9di.cloudfront.net/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        "ap-northeast-1" => Some(
            "https://d2ez0feac5q3k.cloudfront.net/latest/gzip/CloudFormationResourceSpecification.json",
        ),
        _ => None,
    }
}

pub fn default_region() -> &'static str {
    "us-east-1"
}

pub fn download_specification(region: &str) -> Result<String> {
    let url = specification_url(region)
        .with_context(|| format!("unknown region {region:?}; known regions: {:?}", known_regions()))?;
    let response = reqwest::blocking::get(url)
        .with_context(|| format!("failed to download CloudFormation specification from {url}"))?
        .error_for_status()
        .with_context(|| format!("HTTP error downloading CloudFormation specification from {url}"))?;

    let bytes = response
        .bytes()
        .context("failed to read CloudFormation specification response body")?;

    // Some endpoints serve raw JSON, others gzip despite the URL path.
    if bytes.starts_with(b"{") {
        return Ok(String::from_utf8(bytes.to_vec()).context("specification is not valid UTF-8")?);
    }

    use flate2::read::GzDecoder;
    use std::io::Read;
    let mut decoder = GzDecoder::new(&bytes[..]);
    let mut json = String::new();
    decoder
        .read_to_string(&mut json)
        .context("failed to decompress gzip CloudFormation specification")?;
    Ok(json)
}

pub fn known_regions() -> &'static [&'static str] {
    &[
        "us-east-1",
        "us-east-2",
        "us-west-1",
        "us-west-2",
        "eu-west-1",
        "eu-central-1",
        "ap-southeast-1",
        "ap-northeast-1",
    ]
}
