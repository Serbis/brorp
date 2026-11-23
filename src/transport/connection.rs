use crate::prelude::*;
use async_trait::async_trait;
use anyhow::{Result};

/// The connection abstraction that the implementation must implement for
/// specific type of network layer
pub trait Connection: Send + Sync {
  
/// Separate the connection into a read side and a write side, example for 
/// tokio TcpStrem:
/// ``` 
/// fn split(self: Box<TcpConnection>) -> (Box<dyn ReadHalf>, Box<dyn WriteHalf>) { 
///   let (rh, wh) = self.socket.into_split(); 
///   let con_rh = TcpConnectionRh { rh }; 
///   let con_wh = TcpConnectionWh { wh }; 
/// 
///   (Box::new(con_rh), Box::new(con_wh)) 
/// } 
/// ``` 
/// 
/// # Returns - a tuple of implementations of the read and write sides (see below)
/// 
  fn split(self: Box<Self>) -> (Box<dyn ReadHalf>, Box<dyn WriteHalf>);
}

/// Connection read side contract
#[async_trait]
pub trait ReadHalf: Send + Sync {

  /// Read data from connection
  /// 
  /// # Returns - data
  async fn read(&mut self) -> Result<Vec<u8>>;
}

/// Connection write side contract
#[async_trait]
pub trait WriteHalf: Send + Sync {

  /// Write data from connection
  /// 
  /// # Arguments
  /// `data` - data for send
   async fn write(&mut self, data: &Vec<u8>) -> Result<()>; 
}