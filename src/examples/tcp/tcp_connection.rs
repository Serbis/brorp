use async_trait::async_trait;
use anyhow::{Result};
use brorp::transport::connection::{Connection, ReadHalf, WriteHalf};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpStream, tcp::{OwnedReadHalf, OwnedWriteHalf}}};

pub struct TcpConnection {
    socket: TcpStream,
}

pub struct TcpConnectionRh {
  rh: OwnedReadHalf
}

pub struct TcpConnectionWh {
  wh: OwnedWriteHalf
}

impl TcpConnection {
  pub fn new(socket: TcpStream) -> Self {
    TcpConnection { socket }
  }
}

impl Connection for TcpConnection {
  fn split(self: Box<TcpConnection>) -> (Box<dyn ReadHalf>, Box<dyn WriteHalf>) {
    let (rh, wh) = self.socket.into_split();
    let con_rh = TcpConnectionRh { rh };
    let con_wh = TcpConnectionWh { wh };


    (Box::new(con_rh), Box::new(con_wh))
  }
}

#[async_trait]
impl ReadHalf for TcpConnectionRh {
  async fn read(&mut self) -> Result<Vec<u8>> {
    let mut buffer = vec![0u8; 1024];
    let size = self.rh.read(&mut buffer).await?;
    buffer.truncate(size);

    Ok(buffer)
  }
}

#[async_trait]
impl WriteHalf for TcpConnectionWh {
  async fn write(&mut self, data: &Vec<u8>) -> Result<()> {
    self.wh.write_all(&data).await?;
    Ok(())
  }
}