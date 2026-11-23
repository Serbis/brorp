use async_trait::async_trait;
use brorp::transport::{connection::Connection, connector::Connector};
use anyhow::{Result};
use tokio::net::TcpStream;

use crate::tcp_connection::TcpConnection;

pub struct TcpConnector {
  addr: String
}

impl TcpConnector {
  pub fn new(addr: &str) -> Self {
    TcpConnector {
      addr: addr.into()
    }
  }
}

#[async_trait]
impl Connector for TcpConnector {
  async fn connect(&self) -> Result<Box<dyn Connection>> {
    match TcpStream::connect(&self.addr).await {
        Ok(socket) => {
          let connection = TcpConnection::new(socket);
          Ok(Box::new(connection))
        },
        Err(e) => Err(e.into()),
    }
  }
}