use cdk_core::{cfn, CfnResource, Stack};

use super::CONTAINER_PORT;

pub struct AlbResources {
    pub target_group: CfnResource,
    pub listener: CfnResource,
}

impl AlbResources {
    pub fn create(stack: &mut Stack) -> Self {
        let load_balancer = CfnResource::new(
            stack,
            "LoadBalancer",
            "AWS::ElasticLoadBalancingV2::LoadBalancer",
            serde_json::json!({
                "Name": "hello-cdk-alb",
                "Scheme": "internet-facing",
                "Type": "application",
                "Subnets": [
                    cfn::r#ref("PublicSubnet1"),
                    cfn::r#ref("PublicSubnet2")
                ],
                "SecurityGroups": [cfn::r#ref("AlbSecurityGroup")],
                "Tags": [{ "Key": "Name", "Value": "hello-cdk-alb" }]
            }),
        );

        let target_group = CfnResource::new(
            stack,
            "TargetGroup",
            "AWS::ElasticLoadBalancingV2::TargetGroup",
            serde_json::json!({
                "Name": "hello-cdk-tg",
                "Port": CONTAINER_PORT,
                "Protocol": "HTTP",
                "TargetType": "ip",
                "VpcId": cfn::r#ref("Vpc"),
                "HealthCheckEnabled": true,
                "HealthCheckPath": "/",
                "HealthCheckProtocol": "HTTP",
                "Matcher": { "HttpCode": "200-399" }
            }),
        );

        let listener = CfnResource::new(
            stack,
            "HttpListener",
            "AWS::ElasticLoadBalancingV2::Listener",
            serde_json::json!({
                "LoadBalancerArn": cfn::r#ref("LoadBalancer"),
                "Port": 80,
                "Protocol": "HTTP",
                "DefaultActions": [{
                    "Type": "forward",
                    "TargetGroupArn": cfn::r#ref("TargetGroup")
                }]
            }),
        );
        listener.add_dependency(stack, &load_balancer);
        listener.add_dependency(stack, &target_group);

        Self {
            target_group,
            listener,
        }
    }
}
