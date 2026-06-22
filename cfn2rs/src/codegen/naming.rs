use heck::{ToLowerCamelCase, ToSnakeCase};

/// AWS service name (e.g. `S3`) -> Rust module name (e.g. `aws_s3`).
pub fn service_module_name(service: &str) -> String {
    if service.eq_ignore_ascii_case("s3") {
        return "aws_s3".to_string();
    }
    format!("aws_{}", service.to_snake_case())
}

/// `AWS::S3::Bucket` -> `CfnBucket`
pub fn resource_struct_name(resource_fqn: &str) -> String {
    let resource = resource_fqn.rsplit("::").next().unwrap_or(resource_fqn);
    format!("Cfn{resource}")
}

/// Property type FQN -> unique Rust struct name.
///
/// Resource-scoped types are prefixed with their resource name (e.g.
/// `AWS::S3::Bucket.BucketEncryption` -> `BucketBucketEncryptionProperty`) to
/// avoid collisions when multiple resources define similarly named types.
pub fn property_struct_name(property_fqn: &str) -> String {
    if property_fqn == "Tag" {
        return "CfnTag".to_string();
    }

    let Some((resource_fqn, prop_name)) = property_fqn.split_once('.') else {
        return format!("{property_fqn}Property");
    };

    let resource = resource_fqn.rsplit("::").next().unwrap_or(resource_fqn);
    format!("{resource}{prop_name}Property")
}

/// CloudFormation property name -> Rust field name in snake_case.
pub fn field_name(property_name: &str) -> String {
    let snake = property_name.to_snake_case();
    escape_rust_keyword(&snake)
}

/// `CfnBucket` -> `bucket_attributes`
pub fn attribute_module_name(resource_struct_name: &str) -> String {
    let without_prefix = resource_struct_name
        .strip_prefix("Cfn")
        .unwrap_or(resource_struct_name);
    format!("{}_attributes", without_prefix.to_snake_case())
}

/// CloudFormation attribute name -> Rust const name (e.g. `ATTR_ARN`).
pub fn attribute_const_name(attribute_name: &str) -> String {
    let camel = attribute_name.to_lower_camel_case();
    format!("ATTR_{}", camel.to_snake_case().to_uppercase())
}

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
];

fn escape_rust_keyword(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_struct_name_examples() {
        assert_eq!(resource_struct_name("AWS::S3::Bucket"), "CfnBucket");
        assert_eq!(resource_struct_name("AWS::EC2::VPC"), "CfnVPC");
    }

    #[test]
    fn field_name_escapes_keywords() {
        assert_eq!(field_name("Type"), "r#type");
        assert_eq!(field_name("BucketName"), "bucket_name");
    }

    #[test]
    fn property_struct_name_is_unique_per_resource() {
        assert_eq!(
            property_struct_name("AWS::S3::Bucket.BucketEncryption"),
            "BucketBucketEncryptionProperty"
        );
        assert_eq!(
            property_struct_name("AWS::S3::AccessPoint.PublicAccessBlockConfiguration"),
            "AccessPointPublicAccessBlockConfigurationProperty"
        );
        assert_eq!(property_struct_name("Tag"), "CfnTag");
    }
}
