use cdk_core::{cfn, CfnResource, Stack};

use super::{CONTAINER_NAME, CONTAINER_PORT, CLUSTER_NAME, SERVICE_NAME};
use super::iam::IamResources;

pub struct EcsResources {
    pub service: CfnResource,
}

impl EcsResources {
    pub fn create(stack: &mut Stack, iam: &IamResources) -> Self {
        CfnResource::new(
            stack,
            "LogGroup",
            "AWS::Logs::LogGroup",
            serde_json::json!({
                "LogGroupName": "/ecs/hello-cdk",
                "RetentionInDays": 7
            }),
        );

        let cluster = CfnResource::new(
            stack,
            "EcsCluster",
            "AWS::ECS::Cluster",
            serde_json::json!({
                "ClusterName": CLUSTER_NAME,
                "ClusterSettings": [{
                    "Name": "containerInsights",
                    "Value": "enabled"
                }]
            }),
        );

        let task_definition = CfnResource::new(
            stack,
            "TaskDefinition",
            "AWS::ECS::TaskDefinition",
            serde_json::json!({
                "Family": "hello-fargate",
                "Cpu": "256",
                "Memory": "512",
                "NetworkMode": "awsvpc",
                "RequiresCompatibilities": ["FARGATE"],
                "ExecutionRoleArn": cfn::r#ref("TaskExecutionRole"),
                "TaskRoleArn": cfn::r#ref("TaskRole"),
                "ContainerDefinitions": [{
                    "Name": CONTAINER_NAME,
                    "Image": "public.ecr.aws/docker/library/nginx:latest",
                    "Essential": true,
                    "PortMappings": [{
                        "ContainerPort": CONTAINER_PORT,
                        "Protocol": "tcp"
                    }],
                    "LogConfiguration": {
                        "LogDriver": "awslogs",
                        "Options": {
                            "awslogs-group": cfn::r#ref("LogGroup"),
                            "awslogs-region": cfn::r#ref("AWS::Region"),
                            "awslogs-stream-prefix": "ecs"
                        }
                    }
                }]
            }),
        );
        task_definition.add_dependency(stack, &iam.task_execution_role);
        task_definition.add_dependency(stack, &iam.task_role);

        let service = CfnResource::new(
            stack,
            "EcsService",
            "AWS::ECS::Service",
            serde_json::json!({
                "ServiceName": SERVICE_NAME,
                "Cluster": cfn::r#ref("EcsCluster"),
                "TaskDefinition": cfn::r#ref("TaskDefinition"),
                "DesiredCount": 2,
                "LaunchType": "FARGATE",
                "HealthCheckGracePeriodSeconds": 60,
                "NetworkConfiguration": {
                    "AwsvpcConfiguration": {
                        "AssignPublicIp": "ENABLED",
                        "Subnets": [
                            cfn::r#ref("PublicSubnet1"),
                            cfn::r#ref("PublicSubnet2")
                        ],
                        "SecurityGroups": [cfn::r#ref("EcsSecurityGroup")]
                    }
                },
                "LoadBalancers": [{
                    "ContainerName": CONTAINER_NAME,
                    "ContainerPort": CONTAINER_PORT,
                    "TargetGroupArn": cfn::r#ref("TargetGroup")
                }]
            }),
        );
        service.add_dependency(stack, &cluster);
        service.add_dependency(stack, &task_definition);

        Self { service }
    }

    pub fn wire_load_balancer(
        service: &CfnResource,
        stack: &mut Stack,
        listener: &CfnResource,
        target_group: &CfnResource,
    ) {
        service.add_dependency(stack, listener);
        service.add_dependency(stack, target_group);
    }
}
