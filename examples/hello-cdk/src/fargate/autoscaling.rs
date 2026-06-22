use cdk_core::{cfn, CfnResource, Stack};

use super::SERVICE_NAME;
use super::ecs::EcsResources;

pub struct AutoscalingResources;

impl AutoscalingResources {
    pub fn create(stack: &mut Stack, ecs: &EcsResources) {
        let scalable_target = CfnResource::new(
            stack,
            "ServiceScalableTarget",
            "AWS::ApplicationAutoScaling::ScalableTarget",
            serde_json::json!({
                "MaxCapacity": 6,
                "MinCapacity": 2,
                "ResourceId": {
                    "Fn::Join": [
                        "/",
                        ["service", cfn::r#ref("EcsCluster"), SERVICE_NAME]
                    ]
                },
                "ScalableDimension": "ecs:service:DesiredCount",
                "ServiceNamespace": "ecs"
            }),
        );
        scalable_target.add_dependency(stack, &ecs.service);

        let cpu_policy = CfnResource::new(
            stack,
            "CpuScalingPolicy",
            "AWS::ApplicationAutoScaling::ScalingPolicy",
            serde_json::json!({
                "PolicyName": "hello-cdk-cpu-scaling",
                "PolicyType": "TargetTrackingScaling",
                "ScalingTargetId": cfn::r#ref("ServiceScalableTarget"),
                "TargetTrackingScalingPolicyConfiguration": {
                    "PredefinedMetricSpecification": {
                        "PredefinedMetricType": "ECSServiceAverageCPUUtilization"
                    },
                    "TargetValue": 60.0,
                    "ScaleInCooldown": 120,
                    "ScaleOutCooldown": 60
                }
            }),
        );
        cpu_policy.add_dependency(stack, &scalable_target);

        let memory_policy = CfnResource::new(
            stack,
            "MemoryScalingPolicy",
            "AWS::ApplicationAutoScaling::ScalingPolicy",
            serde_json::json!({
                "PolicyName": "hello-cdk-memory-scaling",
                "PolicyType": "TargetTrackingScaling",
                "ScalingTargetId": cfn::r#ref("ServiceScalableTarget"),
                "TargetTrackingScalingPolicyConfiguration": {
                    "PredefinedMetricSpecification": {
                        "PredefinedMetricType": "ECSServiceAverageMemoryUtilization"
                    },
                    "TargetValue": 70.0,
                    "ScaleInCooldown": 120,
                    "ScaleOutCooldown": 60
                }
            }),
        );
        memory_policy.add_dependency(stack, &scalable_target);
    }
}
