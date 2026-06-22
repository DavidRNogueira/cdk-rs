use std::collections::BTreeSet;

/// Collect logical IDs referenced via CloudFormation intrinsics in `properties`.
///
/// Walks the property tree and records targets of `Ref` and `Fn::GetAtt`.
pub fn collect_intrinsic_references(value: &serde_json::Value) -> BTreeSet<String> {
    let mut references = BTreeSet::new();
    collect_intrinsic_references_recursive(value, &mut references);
    references
}

/// Merge explicit `DependsOn` entries with references inferred from properties.
pub fn resolve_depends_on(
    logical_id: &str,
    properties: &serde_json::Value,
    explicit: &[String],
    stack_resource_ids: &BTreeSet<String>,
) -> Vec<String> {
    let mut depends_on: BTreeSet<String> = explicit.iter().cloned().collect();

    for reference in collect_intrinsic_references(properties) {
        if reference == logical_id {
            continue;
        }
        if stack_resource_ids.contains(&reference) {
            depends_on.insert(reference);
        }
    }

    depends_on.into_iter().collect()
}

fn collect_intrinsic_references_recursive(
    value: &serde_json::Value,
    references: &mut BTreeSet<String>,
) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(serde_json::Value::String(target)) = map.get("Ref") {
                references.insert(target.clone());
            }

            if let Some(serde_json::Value::Array(items)) = map.get("Fn::GetAtt") {
                if let Some(serde_json::Value::String(target)) = items.first() {
                    references.insert(target.clone());
                }
            }

            for child in map.values() {
                collect_intrinsic_references_recursive(child, references);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_intrinsic_references_recursive(item, references);
            }
        }
        serde_json::Value::String(_) | serde_json::Value::Number(_) | serde_json::Value::Bool(_)
        | serde_json::Value::Null => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_ref_and_get_att() {
        let properties = serde_json::json!({
            "Role": { "Fn::GetAtt": ["MyRole", "Arn"] },
            "Bucket": { "Ref": "MyBucket" }
        });

        let references = collect_intrinsic_references(&properties);
        assert_eq!(
            references,
            BTreeSet::from(["MyBucket".to_string(), "MyRole".to_string()])
        );
    }

    #[test]
    fn collects_nested_references() {
        let properties = serde_json::json!({
            "VpcConfig": {
                "SecurityGroupIds": [
                    { "Ref": "MySecurityGroup" }
                ]
            }
        });

        let references = collect_intrinsic_references(&properties);
        assert_eq!(references, BTreeSet::from(["MySecurityGroup".to_string()]));
    }

    #[test]
    fn resolves_only_stack_resources() {
        let properties = serde_json::json!({
            "Role": { "Fn::GetAtt": ["MyRole", "Arn"] },
            "Region": { "Ref": "AWS::Region" }
        });
        let stack_ids = BTreeSet::from(["MyRole".to_string()]);

        let depends_on = resolve_depends_on("MyFunction", &properties, &[], &stack_ids);
        assert_eq!(depends_on, vec!["MyRole"]);
    }

    #[test]
    fn merges_explicit_and_inferred_dependencies() {
        let properties = serde_json::json!({
            "Role": { "Fn::GetAtt": ["MyRole", "Arn"] }
        });
        let stack_ids = BTreeSet::from([
            "MyRole".to_string(),
            "MyVpc".to_string(),
        ]);

        let depends_on = resolve_depends_on(
            "MyFunction",
            &properties,
            &["MyVpc".to_string()],
            &stack_ids,
        );
        assert_eq!(depends_on, vec!["MyRole", "MyVpc"]);
    }

    #[test]
    fn ignores_self_references() {
        let properties = serde_json::json!({
            "Name": { "Ref": "MyResource" }
        });
        let stack_ids = BTreeSet::from(["MyResource".to_string()]);

        let depends_on = resolve_depends_on("MyResource", &properties, &[], &stack_ids);
        assert!(depends_on.is_empty());
    }
}
