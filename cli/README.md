# cdk-cli

CLI for **cdk-rs**. Runs your Rust CDK app and inspects synthesized CloudFormation templates.

## Commands

```bash
cdk synth    # run the app command from cdk.json and write templates
cdk list     # list synthesized stacks in the output directory
```

## Project setup

Create a `cdk.json` in your project root:

```json
{
  "app": "cargo run -p my-cdk-app --quiet --",
  "output": "cdk.out"
}
```

Your app binary should build stacks and call `app.synth()`. The CLI sets `CDK_OUTDIR` (and optionally `CDK_MINIFY=1`) before running the app command.

## Examples

```bash
# From the workspace root (uses ./cdk.json)
cargo run -p cdk-cli -- synth

# Override app command or output directory
cargo run -p cdk-cli -- synth --app "cargo run -p hello-cdk --quiet --" --output /tmp/cdk.out

# List synthesized stacks
cargo run -p cdk-cli -- list
```

## Environment variables

| Variable | Set by | Purpose |
|----------|--------|---------|
| `CDK_OUTDIR` | `cdk synth` | Where `app.synth()` writes templates |
| `CDK_MINIFY` | `cdk synth --minify` | Emit compact JSON (`1` / `true`) |

## Install

```bash
cargo install --path cli
cdk synth
```
