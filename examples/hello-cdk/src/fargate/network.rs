use cdk_core::{cfn, CfnResource, Stack};

pub struct NetworkResources;

impl NetworkResources {
    pub fn create(stack: &mut Stack) -> Self {
        let vpc = CfnResource::new(
            stack,
            "Vpc",
            "AWS::EC2::VPC",
            serde_json::json!({
                "CidrBlock": "10.0.0.0/16",
                "EnableDnsHostnames": true,
                "EnableDnsSupport": true,
                "Tags": [{ "Key": "Name", "Value": "hello-cdk-vpc" }]
            }),
        );

        let internet_gateway = CfnResource::new(
            stack,
            "InternetGateway",
            "AWS::EC2::InternetGateway",
            serde_json::json!({
                "Tags": [{ "Key": "Name", "Value": "hello-cdk-igw" }]
            }),
        );

        let gateway_attachment = CfnResource::new(
            stack,
            "VpcGatewayAttachment",
            "AWS::EC2::VPCGatewayAttachment",
            serde_json::json!({
                "VpcId": cfn::r#ref("Vpc"),
                "InternetGatewayId": cfn::r#ref("InternetGateway"),
            }),
        );
        gateway_attachment.add_dependency(stack, &vpc);
        gateway_attachment.add_dependency(stack, &internet_gateway);

        for (index, octet) in [(0, 1), (1, 2)] {
            CfnResource::new(
                stack,
                format!("PublicSubnet{octet}"),
                "AWS::EC2::Subnet",
                serde_json::json!({
                    "VpcId": cfn::r#ref("Vpc"),
                    "CidrBlock": format!("10.0.{octet}.0/24"),
                    "MapPublicIpOnLaunch": true,
                    "AvailabilityZone": {
                        "Fn::Select": [index, { "Fn::GetAZs": "" }]
                    },
                    "Tags": [{ "Key": "Name", "Value": format!("hello-cdk-public-{octet}") }]
                }),
            );
        }

        CfnResource::new(
            stack,
            "PublicRouteTable",
            "AWS::EC2::RouteTable",
            serde_json::json!({
                "VpcId": cfn::r#ref("Vpc"),
                "Tags": [{ "Key": "Name", "Value": "hello-cdk-public-rt" }]
            }),
        );

        let public_route = CfnResource::new(
            stack,
            "PublicRoute",
            "AWS::EC2::Route",
            serde_json::json!({
                "RouteTableId": cfn::r#ref("PublicRouteTable"),
                "DestinationCidrBlock": "0.0.0.0/0",
                "GatewayId": cfn::r#ref("InternetGateway"),
            }),
        );
        public_route.add_dependency(stack, &gateway_attachment);

        for octet in [1, 2] {
            CfnResource::new(
                stack,
                format!("PublicSubnet{octet}RouteTableAssociation"),
                "AWS::EC2::SubnetRouteTableAssociation",
                serde_json::json!({
                    "SubnetId": cfn::r#ref(format!("PublicSubnet{octet}")),
                    "RouteTableId": cfn::r#ref("PublicRouteTable"),
                }),
            );
        }

        CfnResource::new(
            stack,
            "AlbSecurityGroup",
            "AWS::EC2::SecurityGroup",
            serde_json::json!({
                "GroupDescription": "Allow HTTP to the load balancer",
                "VpcId": cfn::r#ref("Vpc"),
                "SecurityGroupIngress": [{
                    "IpProtocol": "tcp",
                    "FromPort": 80,
                    "ToPort": 80,
                    "CidrIp": "0.0.0.0/0"
                }],
                "Tags": [{ "Key": "Name", "Value": "hello-cdk-alb-sg" }]
            }),
        );

        CfnResource::new(
            stack,
            "EcsSecurityGroup",
            "AWS::EC2::SecurityGroup",
            serde_json::json!({
                "GroupDescription": "Allow traffic from ALB to ECS tasks",
                "VpcId": cfn::r#ref("Vpc"),
                "SecurityGroupIngress": [{
                    "IpProtocol": "tcp",
                    "FromPort": 80,
                    "ToPort": 80,
                    "SourceSecurityGroupId": cfn::r#ref("AlbSecurityGroup")
                }],
                "Tags": [{ "Key": "Name", "Value": "hello-cdk-ecs-sg" }]
            }),
        );

        Self
    }
}
