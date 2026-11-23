use brorp::{frontend::client_frontend::{CallRespnse, ClientFrontend}, server::StashEnvelope};
use crate::proto::methods::{SomeArgs, SomeResp};


pub struct BaseClientFrontend {
  stash: Option<async_channel::Sender<StashEnvelope>>
}

impl BaseClientFrontend {
  pub fn new() -> Self {
    BaseClientFrontend { 
      stash: None
     }
  }

  pub async fn some_method(&self, arg: &SomeArgs) -> CallRespnse<SomeResp> {
    self.call_rpc("some_method", Some(arg)).await
  }
}

impl ClientFrontend for BaseClientFrontend {
  fn set_stash(&mut self, stash: async_channel::Sender<StashEnvelope>) {
    self.stash = Some(stash);
  }
  
  fn stash(&self) -> &Option<async_channel::Sender<StashEnvelope>> {
    &self.stash
  }
}