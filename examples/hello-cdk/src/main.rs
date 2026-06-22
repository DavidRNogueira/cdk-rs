use anyhow::Result;

fn main() -> Result<()> {
    hello_cdk::build_app().synth()?;
    Ok(())
}
