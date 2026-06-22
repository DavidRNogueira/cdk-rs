# cdk-core

Core construct model and CloudFormation synthesis for **cdk-rs**.

## Concepts

| Type | Role |
|------|------|
| `App` | Root of the construct tree; drives synthesis |
| `Stack` | One CloudFormation stack |
| `CfnResource` | Low-level CloudFormation resource (type + properties) |

Generated L1 constructs from `cfn2rs` wrap `CfnResource` and register themselves on a `Stack`.

## Usage

```rust
use cdk_core::{App, Stack};
use cdk_l1::aws_s3::{CfnBucket, CfnBucketProps};

let mut app = App::new();
let stack = Stack::new(&mut app, "MyStack");

CfnBucket::new(
    stack,
    "MyBucket",
    CfnBucketProps {
        bucket_name: Some("my-bucket".into()),
        ..Default::default()
    },
);

app.synth()?; // writes ./cdk.out/MyStack.template.json
```

## Dependencies

Resources can declare explicit CloudFormation ordering with `DependsOn`:

```rust
use cdk_core::{App, CfnResource, Stack};

let mut app = App::new();
let stack = Stack::new(&mut app, "MyStack");

let role = CfnResource::new(stack, "MyRole", "AWS::IAM::Role", ...);
let function = CfnResource::new(stack, "MyFunction", "AWS::Lambda::Function", ...);
function.add_dependency(stack, &role);

app.synth()?;
```

Generated L1 constructs expose the same API:

```rust
bucket_policy.add_dependency(stack, &bucket);
```

### Automatic `DependsOn`

At synth time, `cdk-core` scans each resource's properties for CloudFormation
references (`Ref`, `Fn::GetAtt`) and adds `DependsOn` entries for other
resources in the same stack. Explicit dependencies are merged with inferred ones.

```rust
use cdk_core::cfn;

CfnResource::new(stack, "MyFunction", "AWS::Lambda::Function", serde_json::json!({
    "Handler": "index.handler",
    "Role": cfn::get_att("MyRole", "Arn"),
}));
// → MyFunction automatically DependsOn MyRole
```

Use `cdk_core::cfn::ref` and `cdk_core::cfn::get_att` to build property values.

## Output

Each stack becomes one JSON template:

```
cdk.out/
  MyStack.template.json
```

```json
{
  "AWSTemplateFormatVersion": "2010-09-09",
  "Resources": {
    "MyBucket": {
      "Type": "AWS::S3::Bucket",
      "Properties": {
        "BucketName": "my-bucket"
      }
    }
  }
}
```

## Try it

```bash
cargo run -p hello-cdk
cat cdk.out/HelloCdkStack.template.json
```
