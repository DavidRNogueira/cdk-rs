mod fargate;

use cdk_core::{App, Stack};

use fargate::alb::AlbResources;
use fargate::autoscaling::AutoscalingResources;
use fargate::ecs::EcsResources;
use fargate::iam::IamResources;
use fargate::network::NetworkResources;

/// Defines the hello-cdk Fargate stack with ALB and autoscaling.
pub fn build_app() -> App {
    let mut app = App::new();
    let stack = Stack::new(&mut app, "HelloCdkStack");

    let _network = NetworkResources::create(stack);
    let iam = IamResources::create(stack);
    let alb = AlbResources::create(stack);
    let ecs = EcsResources::create(stack, &iam);
    EcsResources::wire_load_balancer(&ecs.service, stack, &alb.listener, &alb.target_group);
    AutoscalingResources::create(stack, &ecs);

    app
}
