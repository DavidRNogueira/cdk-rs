use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
pub struct RawSpecification {
    #[serde(rename = "ResourceSpecificationVersion")]
    pub resource_specification_version: String,
    #[serde(rename = "ResourceTypes")]
    pub resource_types: BTreeMap<String, ResourceTypeDefinition>,
    #[serde(rename = "PropertyTypes")]
    pub property_types: BTreeMap<String, PropertyTypeDefinition>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResourceTypeDefinition {
    #[serde(rename = "Documentation", default)]
    pub documentation: String,
    #[serde(rename = "Properties", default)]
    pub properties: BTreeMap<String, PropertyDefinition>,
    #[serde(rename = "Attributes", default)]
    pub attributes: BTreeMap<String, AttributeDefinition>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PropertyTypeDefinition {
    #[serde(rename = "Documentation", default)]
    pub documentation: String,
    #[serde(rename = "Properties", default)]
    pub properties: BTreeMap<String, PropertyDefinition>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttributeDefinition {
    #[serde(rename = "PrimitiveType", default)]
    pub primitive_type: Option<String>,
    #[serde(rename = "Type", default)]
    pub complex_type: Option<String>,
    #[serde(rename = "Documentation", default)]
    pub documentation: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PropertyDefinition {
    #[serde(rename = "Documentation", default)]
    pub documentation: String,
    #[serde(rename = "Required", default)]
    pub required: bool,
    #[serde(rename = "PrimitiveType", default)]
    pub primitive_type: Option<String>,
    #[serde(rename = "PrimitiveItemType", default)]
    pub primitive_item_type: Option<String>,
    #[serde(rename = "Type", default)]
    pub complex_type: Option<String>,
    #[serde(rename = "ItemType", default)]
    pub item_type: Option<String>,
    #[serde(rename = "DuplicatesAllowed", default)]
    pub duplicates_allowed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveType {
    String,
    Long,
    Integer,
    Double,
    Boolean,
    Json,
    Timestamp,
}

impl PrimitiveType {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "String" => Some(Self::String),
            "Long" => Some(Self::Long),
            "Integer" => Some(Self::Integer),
            "Double" => Some(Self::Double),
            "Boolean" => Some(Self::Boolean),
            "Json" => Some(Self::Json),
            "Timestamp" => Some(Self::Timestamp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyKind {
    Primitive(PrimitiveType),
    Complex { type_name: String },
    List {
        item_type: Option<String>,
        primitive_item_type: Option<PrimitiveType>,
    },
    Map {
        value_type: Option<String>,
        primitive_item_type: Option<PrimitiveType>,
    },
}

impl PropertyDefinition {
    pub fn kind(&self) -> PropertyKind {
        if let Some(primitive) = self.primitive_type.as_deref().and_then(PrimitiveType::parse) {
            return PropertyKind::Primitive(primitive);
        }

        match self.complex_type.as_deref() {
            Some("List") => PropertyKind::List {
                item_type: self.item_type.clone(),
                primitive_item_type: self
                    .primitive_item_type
                    .as_deref()
                    .and_then(PrimitiveType::parse),
            },
            Some("Map") => PropertyKind::Map {
                value_type: self.item_type.clone(),
                primitive_item_type: self
                    .primitive_item_type
                    .as_deref()
                    .and_then(PrimitiveType::parse),
            },
            Some(type_name) => PropertyKind::Complex {
                type_name: type_name.to_string(),
            },
            None => PropertyKind::Primitive(PrimitiveType::Json),
        }
    }
}
