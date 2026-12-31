use crate::bus::{Bus, BusError, Width};
use crate::ram::Ram;
use crate::uart::Uart;

/// Which device an address belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Ram,
    Uart,
}

/// The definition of a memory map region owned by a device/target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Region {
    base: u32,
    size: u32,
    target: Target,
}
