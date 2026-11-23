use async_trait::async_trait;
use anyhow::{Result};
use brorp::transport::{acceptor::Acceptor, connection::Connection};
use log::error;
use tokio::{net::TcpListener, sync::Mutex};

use crate::tcp_connection::TcpConnection;

pub struct TcpAcceptor {
  addr: String,
  tcp_listener: Mutex<Option<TcpListener>>
}

impl TcpAcceptor {
  pub fn new(
    addr: &str
  ) -> Self {
    TcpAcceptor { 
      addr: addr.into(),
      tcp_listener: Mutex::new(None)
     }
  }
}

#[async_trait]
impl Acceptor for TcpAcceptor {
  async fn bind(&self) -> Result<()> {
    let mut tcp_listener = self.tcp_listener.lock().await;
    if tcp_listener.is_some() {
      error!("Socket is already bind");
    }

    let listener = TcpListener::bind(&self.addr).await?;
    tcp_listener.replace(listener);

    Ok(())
  }
  
  async fn accept(&self) -> Result<Box<dyn Connection>> {
    let tcp_listener = self.tcp_listener.lock().await;
    if tcp_listener.is_none() {
      error!("Socket is not binded")
    }

    let (socket, _) = tcp_listener
      .as_ref()
      .unwrap()
      .accept()
      .await?;

    let conn = TcpConnection::new(socket);

    Ok(Box::new(conn))
  }
}