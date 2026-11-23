use crate::prelude::*;
use async_trait::async_trait;
use anyhow::Result;
use crate::transport::connection::Connection;

/// A contract for implementing the connection abstraction within the semantics 
/// of a Berkeley socket. As with the server-side variant, a "connection" can 
/// represent any network layer that can be modeled as a stable data channel 
/// to and from the server.
#[async_trait]
pub trait Connector: Send + Sync {

  /// Establish a connection to the server, an example based on working with
  /// TCP in tokio:
  /// ```
  /// async fn connect(&self) -> Result<Box<dyn Connection>> {
  ///   match TcpStream::connect(&self.addr).await {
  ///     Ok(socket) => {
  ///       let connection = TcpConnection::new(socket);
  ///         Ok(Box::new(connection))
  ///     },
  ///     Err(e) => Err(e.into()),
  ///  }
  // }
  /// ```
  /// 
  /// # Returns - connection imlemmentation
  async fn connect(&self) -> Result<Box<dyn Connection>>;
}
