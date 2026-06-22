use std::path::Path;

use cfn2rs::{generate, GenerateOptions, ResourceSpecification};

#[test]
fn generates_s3_module_from_minimal_spec() {
    let spec_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/minimal-spec.json");
    let spec = ResourceSpecification::from_json_file(&spec_path).expect("parse fixture spec");

    let output_dir = tempfile::tempdir().expect("tempdir");
    generate(
        &spec,
        output_dir.path(),
        &GenerateOptions {
            services: "S3".to_string(),
        },
    )
    .expect("generate");

    let service_file = output_dir.path().join("src/services/aws_s3.rs");
    let contents = std::fs::read_to_string(&service_file).expect("read generated service file");

    assert!(contents.contains("pub struct CfnBucket"));
    assert!(contents.contains("cdk_core::CfnResource::new"));
    assert!(contents.contains("add_dependency"));
    assert!(contents.contains("pub struct CfnBucketProps"));
    assert!(contents.contains("BucketBucketEncryptionProperty"));
    assert!(contents.contains("types::CfnTag"));
    assert!(contents.contains("ATTR_ARN"));
}

#[test]
fn spec_services_grouping() {
    let spec_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/minimal-spec.json");
    let spec = ResourceSpecification::from_json_file(&spec_path).expect("parse fixture spec");
    let services = spec.services();
    assert!(services.contains_key("S3"));
    assert_eq!(services["S3"].resources.len(), 1);
}
