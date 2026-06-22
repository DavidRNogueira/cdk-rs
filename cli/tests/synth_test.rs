use std::fs;

use tempfile::tempdir;

#[test]
fn synth_runs_app_from_cdk_json() {
    let project = tempdir().unwrap();
    let output = project.path().join("out");

    fs::write(
        project.path().join("cdk.json"),
        format!(
            r#"{{
  "app": "echo '{{}}' > {}/HelloCdkStack.template.json",
  "output": "out"
}}"#,
            output.display()
        ),
    )
    .unwrap();

    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cdk"))
        .arg("synth")
        .arg("--directory")
        .arg(project.path())
        .status()
        .unwrap();

    assert!(status.success());
    assert!(output.join("HelloCdkStack.template.json").is_file());
}
