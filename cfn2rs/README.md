# cfn2rs

Generate Rust L1 CloudFormation constructs from the [CloudFormation resource specification](https://docs.aws.amazon.com/AWSCloudFormation/latest/UserGuide/cfn-resource-specification.html), similar to AWS CDK's `cfn2ts` / `spec2cdk` toolchain.

`cfn2rs` reads the machine-readable CFN spec and emits a `cdk-l1` Rust crate with `Cfn*` structs for each CloudFormation resource type, plus nested property types.

## Quick start

```bash
# Download the latest us-east-1 specification
cargo run -p cfn2rs -- download --output /tmp/CloudFormationResourceSpecification.json

# Generate L1 constructs for all services
cargo run -p cfn2rs -- generate \
  --spec /tmp/CloudFormationResourceSpecification.json \
  --output ./generated/cdk-l1

# Generate only selected services (faster iteration)
cargo run -p cfn2rs -- generate \
  --spec /tmp/CloudFormationResourceSpecification.json \
  --output ./generated/cdk-l1 \
  --services S3,EC2,IAM
```

## Generated code shape

For `AWS::S3::Bucket`, cfn2rs generates:

- `CfnBucket` — L1 resource wrapper with `CFN_RESOURCE_TYPE`
- `CfnBucketProps` — serde-serializable properties (PascalCase in JSON)
- `types::*Property` — nested CloudFormation property types
- `CfnBucketAttributes` — CloudFormation attribute name constants

Example usage (once wired into a CDK runtime):

```rust
use cdk_l1::aws_s3::{CfnBucket, CfnBucketProps};

let bucket = CfnBucket::new(CfnBucketProps {
    bucket_name: Some("my-bucket".into()),
    ..Default::default()
});
```

## Project layout

```
cfn2rs/
  src/
    spec/       # CFN specification parsing
    codegen/    # Rust code generation
    main.rs     # CLI (download, generate)
```

## Roadmap

This is the first building block for a Rust CDK engine:

1. **cfn2rs** (this tool) — L1 construct codegen from CFN specs
2. **cdk-core** — construct tree, synthesis to CloudFormation templates
3. **cdk-cli** — fast Rust-based synth/deploy tooling

## License

Apache-2.0
