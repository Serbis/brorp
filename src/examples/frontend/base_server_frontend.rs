use async_trait::async_trait;
use brorp::frontend::server_frontend::{MethodCallResult, ServerFrontend};
use prost::Message;
use crate::proto::methods::{SomeArgs, SomeResp};

pub struct BaseServerFrontend {}

impl BaseServerFrontend {
  pub fn new() -> Self {
    BaseServerFrontend {}
  }

  async fn some_method(&self, arg: &SomeArgs) -> MethodCallResult {
    let txt = format!("{} {}", arg.to, "World");
    let response = SomeResp {
      from: txt,
    };

    MethodCallResult::Sucess(response.encode_to_vec())
  }
}

#[async_trait]
impl ServerFrontend for BaseServerFrontend {
  async fn call(&self, method: &str, arg: &Option<Vec<u8>>) -> MethodCallResult {
    match method {
      "some_method" => {
        let arg = SomeArgs::decode(&arg.as_ref().unwrap()[..]).unwrap();
        self.some_method(&arg).await
      },
      _ => MethodCallResult::Error(0, "UnsupportedMethod".into())
    }
  }
}