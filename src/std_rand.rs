#![cfg(feature = "tokio")]
use rand::Rng;
use crate::port::rand::Rand;


#[derive(Clone)]
pub struct StdRand {}

impl Rand for StdRand {
    fn get_u32(&self) -> u32 {
        rand::rng().next_u32()
    }
}