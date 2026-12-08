use crate::{prelude::*, transport::cobs};


/// Instrument indented for fully encapsulate binary and protobuf logic of rpc
/// packets
pub struct Packetizer {
  // Pacekt construcion buffer (see unsrip doc)
  buffer: RefCell<Vec<u8>>, 
}

impl Packetizer {
  pub fn new() -> Self {
    Packetizer {
      buffer: RefCell::new(Vec::with_capacity(1024))
    }
  }
  
  /// Construct binary packet blobs from cobs data stream. This funcion accepts any
  /// fragments with any granulation of cobs encoded data, collects them into full
  /// frames, through use of internal buffer. Decode cobs and returns as separate 
  /// packets binary blobs
  /// 
  /// #Arguments
  /// `data` - framed cobs data
  /// 
  /// #Returns - Zero, one or more decoded binary packets
  pub fn unstrip(&self, data: &[u8]) -> Vec<Vec<u8>> {
    let mut output: Vec<Vec<u8>> = vec![];
    let mut last_dp = 0;
    
    let mut buffer = self.buffer.borrow_mut();

    for (index, &value) in data.iter().enumerate() {
      if value == 0x00 {
        buffer.extend_from_slice(&data[last_dp..index + 1]);
        
        if let Some(packet) = cobs::decode(&buffer) {
          output.push(packet);
        } else {
          warn!("Untable to decode cobs data:\n{}", const_hex::encode_upper(&*buffer));
        }
        
        *buffer = vec![];
        last_dp = index + 1;
      }
    }
    
    if last_dp < data.len() {
      buffer.extend_from_slice(&data[last_dp..]);
    }
    
    
    return output;
  }
  
  /// Encode some data with 0x00 terminated cobs
  ///
  /// #Arguments
  /// `data` - payload for encoding
  /// 
  /// #Returns - encoded data
  pub fn strip(&self, data: &[u8]) -> Vec<u8> {
    cobs::encode(data)
  }
}


