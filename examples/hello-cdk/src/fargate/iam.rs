use cdk_core::{CfnResource, Stack};

pub struct IamResources {
    pub task_execution_role: CfnResource,
    pub task_role: CfnResource,
}

impl IamResources {
    pub fn create(stack: &mut Stack) -> Self {
        let task_execution_role = CfnResource::new(
            stack,
            "TaskExecutionRole",
            "AWS::IAM::Role",
            serde_json::json!({
                "AssumeRolePolicyDocument": {
                    "Version": "2012-10-17",
                    "Statement": [{
                        "Effect": "Allow",
                        "Principal": { "Service": "ecs-tasks.amazonaws.com" },
                        "Action": "sts:AssumeRole"
                    }]
                },
                "ManagedPolicyArns": [
                    "arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy"
                ]
            }),
        );

        let task_role = CfnResource::new(
            stack,
            "TaskRole",
            "AWS::IAM::Role",
            serde_json::json!({
                "AssumeRolePolicyDocument": {
                    "Version": "2012-10-17",
                    "Statement": [{
                        "Effect": "Allow",
                        "Principal": { "Service": "ecs-tasks.amazonaws.com" },
                        "Action": "sts:AssumeRole"
                    }]
                }
            }),
        );

        Self {
            task_execution_role,
            task_role,
        }
    }
}
