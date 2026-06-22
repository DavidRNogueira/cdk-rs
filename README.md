# cdk-rs

A Rust-native AWS CDK engine. Write constructs in Rust and synthesize CloudFormation templates with a fast Rust toolchain.

## Status

Early development. The first component is **cfn2rs**, a code generator that produces L1 CloudFormation constructs from the official CFN resource specification (the Rust equivalent of AWS CDK's `cfn2ts` / `spec2cdk`).

## Workspace

| Crate | Description |
|-------|-------------|
| [cfn2rs](./cfn2rs) | CLI tool to generate `cdk-l1` Rust crates from CloudFormation specs |
| [core](./core) | Construct model (`App`, `Stack`, `CfnResource`) and CloudFormation synthesis |
| [cli](./cli) | `cdk` CLI — `synth` and `list` commands |
| [hello-cdk](./examples/hello-cdk) | Example app that synthesizes an S3 bucket template |

## Quick start

```bash
# Synthesize via the CDK CLI (reads ./cdk.json)
cargo run -p cdk-cli -- synth
cat cdk.out/HelloCdkStack.template.json

# Or run the example app directly
cargo run -p hello-cdk
```

### Regenerate L1 constructs

```bash
cargo build -p cfn2rs
cargo run -p cfn2rs -- download --output /tmp/cfn-spec.json
cargo run -p cfn2rs -- generate --spec /tmp/cfn-spec.json --output ./cfn2rs/generated/cdk-l1
```

See [cfn2rs/README.md](./cfn2rs/README.md) for full documentation.

## Roadmap

1. **cfn2rs** — L1 construct codegen from CFN specs
2. **cdk-core** — construct model and CloudFormation synthesis
3. **cdk-cli** — `cdk synth` / `cdk list`

## License

Apache-2.0
