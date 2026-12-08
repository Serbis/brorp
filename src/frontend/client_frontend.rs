use crate::prelude::*;
use anyhow::{anyhow, Error};
use async_trait::async_trait;

use crate::{proto::rpc::rpc_response::Respnse, server::StashEnvelope};

/// Result of a remote RPC method execution
#[derive(Debug)]
pub enum CallRespnse<R> {
  /// Successful result returns the response body
  Success(Option<R>),

  /// Business-level error on the receiving side (for example an invalid method
  /// argument)
  BusinessError(u32, String),

  /// An error originating either from the server/client itself (e.g., a lost
  /// connection) or from external code on the server side that does not fall 
  /// under the definition of a business-level error.
  InternalError(Error),

  /// Call execution timeout
  Timeout
}

/// Contract for implementing the client front-end through which application code
/// can interact via RPC with a remote server
#[async_trait]
pub trait ClientFrontend {

  /// Registers a channel for transmitting outgoing call wrappers. This 
  /// method called by the client internal code in creation and passes the
  /// channel, which will then be read waiting for outgoing calls 
  /// 
  /// # Arguments 
  /// `stash` - outgoing call registration channel
  fn set_stash(&mut self, stash: async_channel::Sender<StashEnvelope>);

  /// Retrieves the previously established outbound call channel. This method
  /// is required for the default functions of this trait to work.
  ///
  /// # Returns - the outbound call channel
  fn stash(&self) -> &Option<async_channel::Sender<StashEnvelope>>;
  
  /// Perform an RPC call with a block of arguments
  /// 
  /// # Example
  /// ```
  /// pub async fn some_method(&self, args: &SomeArgs) -> CallRespnse<SomeResp> {
  ///  self.call_rpc("some_method", Some(&args)).await
  /// }
  /// ```
  /// 
  /// # Arguments
  /// `call` - rpc method name
  /// `body` - an argument represented by a protobuf message
  /// 
  /// # Returns - result of RPC call
  /// 
  async fn call_rpc<Req, Resp>(
    &self,
    call: &str,
    body: Option<&Req>,
  ) -> CallRespnse<Resp>
  where
  Req:  prost::Message + Sync,
  Resp: prost::Message + Default + Send,
  Self: Sized
  {
    let data = body.map(|b| b.encode_to_vec());
    
    let (awaiter, responder) = async_oneshot::oneshot::<Respnse>();
    
    let envelope = StashEnvelope {
      call: call.into(),
      data,
      awaiter,
    };
    
    let Some(stash) = self.stash().as_ref() else {
      return CallRespnse::InternalError(anyhow!("stash not initialized"));
    };
    stash.send(envelope).await.unwrap();

     #[cfg(feature = "tokio")]
    let result = {
      tokio::time::timeout(Duration::from_secs(5), responder).await
    };

    #[cfg(feature = "embassy")]
    let result = {
      embassy_time::with_timeout(Duration::from_secs(5), responder).await
    };
    
    match result {
        Ok(Ok(response)) => {
          match response {
            Respnse::Success(success) => {
              if success.data.is_some() {
                match Resp::decode(&success.data.unwrap()[..]) {
                  Ok(response) => {
                    CallRespnse::Success(Some(response))
                  },
                  Err(e) => {
                    CallRespnse::InternalError(e.into())
                  },
                }
              } else {
                CallRespnse::Success(None)
              }
              
            },
            Respnse::Error(error) => {
              CallRespnse::BusinessError(error.code, error.message)
            },
          }
        },
        Ok(Err(_)) => {
           CallRespnse::InternalError(anyhow!("Oneshot closed"))
        },
        Err(_) => {
          CallRespnse::Timeout
        }
    }
  }
  
  /// Same as call_rpc but whithout argement
  /// 
  /// # Arguments
  /// `call` - rpc method name
  /// 
  /// # Returns - result of RPC call
  /// 
  async fn call_rpc_no_body<Resp>(&self, call: &str) -> CallRespnse<Resp>
  where
  Resp: prost::Message + Default + Send,
  Self: Sized
  {
    self.call_rpc::<(), Resp>(call, None).await
  }
}