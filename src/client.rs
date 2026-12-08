use crate::{port::rand::Rand, prelude::*, transport::packetizer::Packetizer};
use async_channel::Receiver;
use bon::bon;
use prost::Message;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};
#[cfg(feature = "embassy")]
use embassy_futures::select::{select};
use crate::{frontend::client_frontend::ClientFrontend, proto::rpc::{RpcRequest, RpcResponse, rpc_response}, server::StashEnvelope, transport::{connection::{ReadHalf, WriteHalf}, connector::Connector}};

type AwaitersMap = Arc<Mutex<CriticalSectionRawMutex, HashMap<u32, async_oneshot::Sender<rpc_response::Respnse>>>>;
type Stash = Receiver<StashEnvelope>;
type ConnectorType = Arc<dyn Connector>;
type ReadHalfType = Box<dyn ReadHalf>;
type WriteHalfType = Box<dyn WriteHalf>;
type RandType = Arc<dyn Rand>;

pub struct Client {}


/// RPC client
#[bon]
impl Client {
  
/// Create a new client. Example:
///
/// ```
/// let mut client_frontend = SomeClientFrontend::new(); 
/// let tcp_connector = TcpConnector::new("127.0.0.1:4455"); 
/// let client = Client::builder()
///   .client_frontend(&mut ota_client_frontend)
///   .connector(Arc::new(tcp_connector))
///   .build(); 
/// let result = client_frontend.some_call(1).await;
/// ```
/// 
/// # Arguments
/// `connector` - an implementation of the connector
/// `client_frontend` - an implementation of the client frontend
/// `spawner` - a task spawner, if the client is running in an embassy environment
/// ```
///
/// # Return - a client instance
  #[builder]
  pub fn new(
    connector: Arc<dyn Connector>,
    client_frontend: &mut dyn ClientFrontend,
    #[cfg(feature = "embassy")]
    spawner: &embassy_executor::Spawner,
    #[cfg(feature = "embassy")]
    rand: Option<Arc<dyn Rand>>,
  ) -> Self {
    let (stash_sender, stash_receiver) = async_channel::bounded(128);
    let awaiters_map = Arc::new(Mutex::new(HashMap::new()));
    

    client_frontend.set_stash(stash_sender);


    #[cfg(feature = "tokio")]
    {
      use crate::std_rand::StdRand;

      let rand = Arc::new(StdRand {});
      tokio::spawn(connect_task(connector, awaiters_map.clone(), stash_receiver, rand));
      tokio::spawn(awaiter_clean_task(awaiters_map));
    }

    #[cfg(feature = "embassy")]
    {
      if rand.is_none() {
        panic!("You must define source of entropy (rand)");
      }
      spawner.spawn(connect_task(connector, awaiters_map.clone(), stash_receiver, rand.unwrap()).unwrap());
      spawner.spawn(awaiter_clean_task(awaiters_map).unwrap());
    }

    Client {}
  }
}

/// This task manages the connection to the server. Through the connector she
/// establishes with him connection, launches read and write subtasks and then
/// monitors its state if it fails, then tries to recreate it
#[cfg_attr(feature = "embassy", embassy_executor::task)]
async fn connect_task(connector: ConnectorType, awaiters: AwaitersMap, stash: Stash, rand: RandType) {
  loop {
    match connector.connect().await {
      Ok(nc) => {
        info!("Connection established");
        let (rh, wh) = nc.split();

        #[cfg(feature = "tokio")]
        tokio::select! {
            _ = read(rh, awaiters.clone()) => {}
            _ = write(stash.clone(), wh, awaiters.clone(), rand.clone()) => {}
        };

        #[cfg(feature = "embassy")]
          select(
          read(rh, awaiters.clone()),
          write(stash.clone(), wh, awaiters.clone(), rand.clone())
        ).await;
      },
      Err(e) => {
        let error_string = format!("Unable to establish connection due error: {e}");
        error!("{}", error_string);
      }
    }

    #[cfg(feature = "embassy")]
    embassy_time::Timer::after(Duration::from_secs(1)).await;
    #[cfg(feature = "tokio")]
    tokio::time::sleep(Duration::from_secs(1)).await;
  }
}

/// Connection reading task, it processes responses and events from the 
/// server, receiving raw decodes the data and then forwards it to the 
/// awaiting future
async fn read(mut read_half: ReadHalfType, awaiters: AwaitersMap) {
  let packetizer = Packetizer::new();

  loop {
    match read_half.read().await {
      Ok(data) => {
        let packets = packetizer.unstrip(&data);
        for p in packets.iter() {
          match RpcResponse::decode(&p[..]) {
            Ok(response) => {
              info!("Response: {}", response.id);
              let mut awaiters = awaiters.lock().await;
              let awaiter = awaiters.remove(&response.id);
              if awaiter.is_some() {
                let mut aw = awaiter.unwrap();
                if !aw.is_closed() {
                  let _ = aw.send(response.respnse.unwrap());
                }
              }
            },
            Err(e) => {
              let error_string = format!("Unable to decode proto message: {e}");
              error!("{}", error_string);
            },
          }
        }
      },
      Err(e) => {
        let error_string = format!("Write error: {e}");
        error!("{}", error_string);
        return;
      },
    }
  }
}

/// A task that manages writes to a connection. It reads from a queue of 
/// requests destined for the server. Upon receiving a request, it encodes 
/// it and sends it to the server, while storing a future that awaits the 
/// response.
async fn write(stash: Stash, mut write_half: WriteHalfType, awaiters: AwaitersMap, rand: RandType) {
  let packetizer = Packetizer::new();

  loop {
    match stash.recv().await {
      Ok(evnvelope) => {
        let id = rand.get_u32();

        let request = RpcRequest {
          id: id,
          call: evnvelope.call.clone(),
          data: evnvelope.data.map(|v| Some(v)).unwrap_or(None)
        };

        let bin = request.encode_to_vec();
        let enc = packetizer.strip(&bin);

        match write_half.write(&enc).await {
          Ok(_) => {
            let mut map = awaiters.lock().await;
            map.insert(id, evnvelope.awaiter);
            debug!("Registered new awaiter with id: {}", id);
          },
          Err(_) => {
            error!("Unable to write data for call {} with id {}, connection broken",
              evnvelope.call, id);
            return;
          },
        }
      },
      Err(e) => {
        let error_string = format!("Enable to process call envelope due error: {}", e);
        error!("{}", error_string);
        return;
      },
    }
  }
}

/// The task is engaged in cleaning up pending future responses, if for some 
/// reason they closed without result (for example due to timeout), but from
/// the internal state of the client they were not deleted
#[cfg_attr(feature = "embassy", embassy_executor::task)]
async fn awaiter_clean_task(awaiters: AwaitersMap) {
  loop {
    {
      let mut awaiters = awaiters.lock().await;
      awaiters.retain(|_, v| {
        if v.is_closed() {
          false
        } else {
          true
        }
      });
    }

    #[cfg(feature = "embassy")]
    embassy_time::Timer::after(Duration::from_secs(5)).await;
    #[cfg(feature = "tokio")]
    tokio::time::sleep(Duration::from_secs(5)).await;
  } 
}