pub mod alb;
pub mod autoscaling;
pub mod ecs;
pub mod iam;
pub mod network;

pub const CLUSTER_NAME: &str = "HelloCluster";
pub const SERVICE_NAME: &str = "HelloFargateService";
pub const CONTAINER_NAME: &str = "web";
pub const CONTAINER_PORT: i64 = 80;
