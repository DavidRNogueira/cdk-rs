use std::collections::BTreeMap;

use serde::Serialize;

/// A synthesized CloudFormation template.
#[derive(Debug, Clone, Serialize)]
pub struct CloudFormationTemplate {
    #[serde(rename = "AWSTemplateFormatVersion")]
    pub format_version: String,
    #[serde(rename = "Resources")]
    pub resources: BTreeMap<String, TemplateResource>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateResource {
    #[serde(rename = "Type")]
    pub resource_type: String,
    #[serde(
        rename = "Properties",
        skip_serializing_if = "serde_json::Value::is_null"
    )]
    pub properties: serde_json::Value,
    #[serde(rename = "DependsOn", skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
}

impl CloudFormationTemplate {
    pub fn new() -> Self {
        Self {
            format_version: "2010-09-09".to_string(),
            resources: BTreeMap::new(),
        }
    }
}

impl Default for CloudFormationTemplate {
    fn default() -> Self {
        Self::new()
    }
}
