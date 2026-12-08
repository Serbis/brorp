use crate::{prelude::*, transport::packetizer::Packetizer};
use bon::bon;
use anyhow::{anyhow, Result};
use crate::logging::{error, info, warn};
use prost::Message;
use crate::{frontend::server_frontend::{MethodCallResult, ServerFrontend}, proto::rpc::{RpcError, RpcRequest, RpcResponse, RpcSuccess, rpc_response::{self, Respnse}}, transport::{acceptor::Acceptor, connection::Connection}};

type AcceptorType = Arc<dyn Acceptor>;
type ServerFrontendType = Arc<dyn ServerFrontend>;

/// Инкапсулирует исходящий вызов от
pub struct StashEnvelope {
  pub call: String,
  pub data: Option<Vec<u8>>,
  pub awaiter: async_oneshot::Sender<rpc_response::Respnse>
}

pub struct Server {
  acceptor: AcceptorType,
  server_frontend: ServerFrontendType
}

#[bon]
impl Server {
  
  /// Create a new RPC server. Example:
  /// 
  /// ```
  /// let tcp_acceptor = TcpAcceptor::new("127.0.0.1:4455");
  /// let frontend = OtaServerFrontend::new();
  /// let rpc_server = Server::builder()
  ///   .acceptor(Arc::new(tcp_acceptor))
  ///   .server_frontend(Arc::new(frontend))
  ///   .build();
  /// rpc_server.run().await;
  /// ```
  /// 
  /// # Arguments
  /// `acceptor` - implementation of a connection acceptor 
  /// `server_frontend` - implementation of the server frontend
  #[builder]
  pub fn new(
    acceptor: Arc<dyn Acceptor>,
    server_frontend: Arc<dyn ServerFrontend>,
  ) -> Self {
    
    Server { 
      acceptor,
      server_frontend 
    }
  }
  
/// Start the server, this operation blocks the calling thread until the 
/// server shuts down or canceled 
/// 
/// `spawner` - task spawner if the work takes place in embassy
  pub async fn run(
    &self,
    #[cfg(feature = "embassy")]
    spawner: embassy_executor::Spawner
  ) -> Result<()> {
    #[cfg(feature = "tokio")]
    acceptor_task(self.acceptor.clone(), self.server_frontend.clone())
      .await
      .map_err(|e| anyhow!("Brorp server was failed due error: {e}"))?;

    #[cfg(feature = "embassy")]
    acceptor_task(spawner, self.acceptor.clone(), self.server_frontend.clone())
      .await
      .map_err(|e| anyhow!("Brorp server was failed due error: {e}"))?;
    Ok(())
  }
}

/// This task waits for incoming connections; upon receiving a connection, 
/// it generates a task to process it and again waits for a new connection
async fn acceptor_task(
  #[cfg(feature = "embassy")]
  spawner: embassy_executor::Spawner,
  acceptor: AcceptorType,
  server_frontend: ServerFrontendType
) -> Result<()> {
  acceptor.bind().await?;
    
  info!("Brorp server was started");

  loop {
    match acceptor.accept().await {
      Ok(conn) => {
        info!("Accepted new connection");
        #[cfg(feature = "tokio")]
        tokio::spawn(connetion_task(conn, server_frontend.clone()));
        #[cfg(feature = "embassy")]
        spawner.spawn(connetion_task(conn, server_frontend.clone()).unwrap());
      }
      Err(e) => {
        let error_string = format!("Unable to accept connection due error: {}", e);
        error!("{}", error_string);

          #[cfg(feature = "embassy")]
        embassy_time::Timer::after(Duration::from_secs(5)).await;
        #[cfg(feature = "tokio")]
        tokio::time::sleep(Duration::from_secs(5)).await;

        continue;
      }
    }
  }
}

/// A task for managing connections and processing incoming messages. It 
/// handles reading and writing data, encoding/decoding packets, and invoking 
/// the appropriate frontend methods.
#[cfg_attr(feature = "embassy", embassy_executor::task)]
async fn connetion_task(conn: Box<dyn Connection>, server_frontend: ServerFrontendType) {    
  let (mut read_half, mut write_half) = conn.split();
  let packetizer = Packetizer::new();
  loop {
    match read_half.read().await {
      Ok(data) => {
        let packets = packetizer.unstrip(&data);
        for p in packets.iter() {
          match RpcRequest::decode(&p[..]) {
            Ok(request) => {
              info!("Incoming call: {}, {}", request.id, request.call);
              let response = match server_frontend.call(&request.call, &request.data).await {
                MethodCallResult::Sucess(data) => {
                  info!("Success reponse for call: {}, {}", request.id, request.call);
                  RpcResponse {
                      id: request.id,
                      respnse: Some(
                      Respnse::Success(
                        RpcSuccess { data }
                      )
                    ) 
                  }
                },
                MethodCallResult::Error(code, message) => {
                  warn!("Business error reponse for call: {}, {}, {}, {}", 
                    request.id, request.call, code, message);
                  RpcResponse {
                      id: request.id,
                      respnse: Some(
                      Respnse::Error(
                        RpcError { 
                          code, message
                        }
                      )
                    ) 
                  }
                },
              };

              let buf = response.encode_to_vec();
              let bin = packetizer.strip(&buf);

              match write_half.write(&bin).await {
                Ok(_) => {
                  info!("Service write OK");
                },
                Err(e) => {
                  let error_string = format!("Unable to write response due connection error: {e}");
                  error!("{}", error_string);
                  return;
                },
              }
            },
            Err(e) => {
              let error_string = format!("Unable to decode proto message: {e}");
              error!("{}", error_string);
            },
          }
        }
      }        
      Err(e) => {
        let error_string = format!("Unable to read from connection due error: {}",  e);
        error!("{}", error_string);
        return;
      }
    }
  }
}