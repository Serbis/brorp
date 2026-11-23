#![cfg_attr(feature = "embassy", no_std)]
#[allow(warnings)]

extern crate alloc;

pub mod prelude {
    #[cfg(feature = "tokio")]
    pub use core::time::Duration;
    #[cfg(feature = "embassy")]
    pub use embassy_time::Duration;
    
    pub use alloc::sync::Arc;
    pub use alloc::boxed::Box;
    pub use alloc::vec::Vec;
    pub use alloc::vec;
    pub use alloc::string::String;
    pub use alloc::string;
    pub use alloc::format;
    pub use alloc::string::ToString;
    pub use hashbrown::HashMap;
    pub use core::cell::RefCell;
    pub use crate::logging::*;
}

pub mod transport;
pub mod server;
pub mod packetizer;
pub mod cobs;
pub mod client;
pub mod frontend;
pub mod proto;

pub(crate) mod logging {
    #[cfg(feature = "defmt")]
    pub use defmt::{error, info, warn, debug};

    #[cfg(all(feature = "log", not(feature = "defmt")))]
    pub use log::{error, info, warn, debug};
}
