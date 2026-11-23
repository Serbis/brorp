use crate::prelude::*;
use async_trait::async_trait;
use anyhow::Result;
use crate::transport::connection::Connection;

/// A contract for implementing a universal connection acceptor. Semantically,
/// it mirrors the logic of a Berkeley server socket, but in practice, it can
/// be backed by anything that can be represented as an abstract connection.
/// For instance, when working with MQTT, the `bind` method might verify the
/// server's availability for a connection, while `accept` could monitor for
/// the emergence of device RX/TX queues and return a connection once they
/// become available (refer to the keep-alive mechanism in MQTT).
#[async_trait]
pub trait Acceptor: Send + Sync {

    /// Explain the acceptor binding process in Berkeley socket terminology
    async fn bind(&self) -> Result<()>;

    /// Initiate the process of accepting connections; this method should return
    /// a connection if the conditions corresponding to this abstraction are met.
    //
    /// # Returns - an implementation of a connection
    async fn accept(&self) -> Result<Box<dyn Connection>>;
}