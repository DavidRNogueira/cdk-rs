//! Core CDK library: construct tree, CloudFormation resources, and synthesis.
//!
//! ```ignore
//! use cdk_core::{App, Stack, CfnResource};
//! use cdk_l1::aws_s3::{CfnBucket, CfnBucketProps};
//!
//! let mut app = App::new();
//! let stack = Stack::new(&mut app, "MyStack");
//! CfnBucket::new(stack, "MyBucket", CfnBucketProps {
//!     bucket_name: Some("my-demo-bucket".into()),
//!     ..Default::default()
//! });
//! app.synth("./cdk.out")?;
//! ```

mod app;
mod cfn_resource;
mod reference;
mod stack;
mod template;

pub use app::{output_dir_from_env, App, SynthOptions};
pub use cfn_resource::{CfnResource, ResourceRef};
pub use reference::{collect_intrinsic_references, resolve_depends_on};
pub use stack::Stack;
pub use template::CloudFormationTemplate;

pub mod cfn {
    //! Helpers for CloudFormation intrinsic functions in resource properties.
    use serde_json::{json, Value};

    pub fn r#ref(logical_id: impl Into<String>) -> Value {
        json!({ "Ref": logical_id.into() })
    }

    pub fn get_att(logical_id: impl Into<String>, attribute: impl Into<String>) -> Value {
        json!({ "Fn::GetAtt": [logical_id.into(), attribute.into()] })
    }
}

pub mod prelude {
    pub use crate::{App, CfnResource, ResourceRef, Stack, SynthOptions};
}
