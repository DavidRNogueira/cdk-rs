use serde::Serialize;

use crate::stack::Stack;

/// Identifies a CloudFormation resource by logical ID for dependency wiring.
pub trait ResourceRef {
    fn cfn_logical_id(&self) -> &str;
}

/// A CloudFormation resource in a stack.
#[derive(Debug, Clone)]
pub struct CfnResource {
    logical_id: String,
    resource_type: String,
    properties: serde_json::Value,
    depends_on: Vec<String>,
}

impl ResourceRef for CfnResource {
    fn cfn_logical_id(&self) -> &str {
        self.logical_id()
    }
}

impl CfnResource {
    pub fn new(
        stack: &mut Stack,
        id: impl Into<String>,
        resource_type: impl Into<String>,
        properties: impl Serialize,
    ) -> Self {
        let logical_id = id.into();
        let resource_type = resource_type.into();
        let properties = serde_json::to_value(properties)
            .unwrap_or_else(|err| panic!("failed to serialize {resource_type} properties: {err}"));

        let resource = Self {
            logical_id: logical_id.clone(),
            resource_type,
            properties,
            depends_on: Vec::new(),
        };
        stack.register_resource(resource.clone());
        resource
    }

    pub fn logical_id(&self) -> &str {
        &self.logical_id
    }

    pub fn resource_type(&self) -> &str {
        &self.resource_type
    }

    pub fn properties(&self) -> &serde_json::Value {
        &self.properties
    }

    pub fn depends_on(&self) -> &[String] {
        &self.depends_on
    }

    /// Declare that `dependency` must be created before this resource.
    ///
    /// Updates the resource record stored on the stack (the returned handle may be a clone).
    pub fn add_dependency(&self, stack: &mut Stack, dependency: &impl ResourceRef) {
        stack.add_resource_dependency(self, dependency);
    }

    pub(crate) fn add_dependency_id(&mut self, dependency_logical_id: String) {
        if dependency_logical_id == self.logical_id {
            panic!(
                "resource {:?} cannot depend on itself",
                self.logical_id
            );
        }
        if !self.depends_on.contains(&dependency_logical_id) {
            self.depends_on.push(dependency_logical_id);
        }
    }
}
