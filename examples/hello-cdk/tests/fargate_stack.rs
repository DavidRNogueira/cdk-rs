use hello_cdk::build_app;

#[test]
fn synthesized_fargate_stack_contains_core_resources() {
    let app = build_app();
    let outdir = tempfile::tempdir().unwrap();
    app.synth_to(outdir.path()).unwrap();

    let template = std::fs::read_to_string(outdir.path().join("HelloCdkStack.template.json")).unwrap();

    for resource in [
        "Vpc",
        "LoadBalancer",
        "TargetGroup",
        "HttpListener",
        "EcsCluster",
        "TaskDefinition",
        "EcsService",
        "ServiceScalableTarget",
        "CpuScalingPolicy",
        "MemoryScalingPolicy",
    ] {
        assert!(
            template.contains(&format!("\"{resource}\"")),
            "expected resource {resource} in template"
        );
    }
}

#[test]
fn ecs_service_depends_on_listener_and_target_group() {
    let app = build_app();
    let outdir = tempfile::tempdir().unwrap();
    app.synth_to(outdir.path()).unwrap();

    let template = std::fs::read_to_string(outdir.path().join("HelloCdkStack.template.json")).unwrap();
    let service_section = template
        .split("\"EcsService\"")
        .nth(1)
        .expect("EcsService resource");

    assert!(service_section.contains("HttpListener"));
    assert!(service_section.contains("TargetGroup"));
    assert!(service_section.contains("LaunchType"));
    assert!(service_section.contains("FARGATE"));
}

#[test]
fn autoscaling_policies_reference_scalable_target() {
    let app = build_app();
    let outdir = tempfile::tempdir().unwrap();
    app.synth_to(outdir.path()).unwrap();

    let template = std::fs::read_to_string(outdir.path().join("HelloCdkStack.template.json")).unwrap();

    assert!(template.contains("ECSServiceAverageCPUUtilization"));
    assert!(template.contains("ECSServiceAverageMemoryUtilization"));
    assert!(template.contains("\"ScalingTargetId\": {\n          \"Ref\": \"ServiceScalableTarget\"\n        }")
        || template.contains("\"ScalingTargetId\":{\"Ref\":\"ServiceScalableTarget\"}"));
}
