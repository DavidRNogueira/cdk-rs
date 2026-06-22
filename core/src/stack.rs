use std::collections::BTreeSet;
use std::fmt;

use crate::app::App;
use crate::cfn_resource::{CfnResource, ResourceRef};
use crate::reference::resolve_depends_on;
use crate::template::{CloudFormationTemplate, TemplateResource};

/// A deployable unit — one CloudFormation stack per `Stack` construct.
#[derive(Debug, Clone)]
pub struct Stack {
    id: String,
    resources: Vec<CfnResource>,
}

impl Stack {
    pub fn new(app: &mut App, id: impl Into<String>) -> &mut Self {
        app.push_stack(id)
    }

    pub(crate) fn internal_new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            resources: Vec::new(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn resources(&self) -> &[CfnResource] {
        &self.resources
    }

    /// Declare that `dependent` must be created after `dependency`.
    pub fn add_resource_dependency<D: ResourceRef, R: ResourceRef>(
        &mut self,
        dependent: &D,
        dependency: &R,
    ) {
        let dependent_id = dependent.cfn_logical_id();
        let dependency_id = dependency.cfn_logical_id();

        if dependent_id == dependency_id {
            panic!("resource {dependent_id:?} cannot depend on itself");
        }

        if self.resource_index(dependency_id).is_none() {
            panic!(
                "dependency resource {dependency_id:?} is not registered in stack {:?}",
                self.id
            );
        }

        let dependent_index = self.resource_index(dependent_id).unwrap_or_else(|| {
            panic!(
                "dependent resource {dependent_id:?} is not registered in stack {:?}",
                self.id
            );
        });

        self.resources[dependent_index].add_dependency_id(dependency_id.to_string());
    }

    pub(crate) fn register_resource(&mut self, resource: CfnResource) {
        if self
            .resources
            .iter()
            .any(|existing| existing.logical_id() == resource.logical_id())
        {
            panic!(
                "duplicate logical id {:?} in stack {:?}",
                resource.logical_id(),
                self.id
            );
        }
        self.resources.push(resource);
    }

    pub(crate) fn synthesize(&self) -> CloudFormationTemplate {
        let stack_resource_ids: BTreeSet<String> = self
            .resources
            .iter()
            .map(|resource| resource.logical_id().to_string())
            .collect();

        let mut template = CloudFormationTemplate::new();
        for resource in &self.resources {
            let depends_on = resolve_depends_on(
                resource.logical_id(),
                resource.properties(),
                resource.depends_on(),
                &stack_resource_ids,
            );

            template.resources.insert(
                resource.logical_id().to_string(),
                TemplateResource {
                    resource_type: resource.resource_type().to_string(),
                    properties: resource.properties().clone(),
                    depends_on,
                },
            );
        }
        template
    }

    fn resource_index(&self, logical_id: &str) -> Option<usize> {
        self.resources
            .iter()
            .position(|resource| resource.logical_id() == logical_id)
    }
}

impl fmt::Display for Stack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.id)
    }
}
