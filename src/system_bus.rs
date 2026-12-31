use crate::bus::{Bus, BusError, Width};
use crate::ram::Ram;
use crate::uart::Uart;

/// Address of the first byte of RAM.
pub const RAM_BASE: u32 = 0x8000_0000;
/// Size of RAM in bytes.
pub const RAM_SIZE: u32 = 1 << 20;
/// Address of the first byte of the UART's registers.
pub const UART_BASE: u32 = 0x1000_0000;
/// Size of the UART's register window in bytes.
pub const UART_SIZE: u32 = 0x100;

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
/// System Bus containing an instance of every device.
#[derive(Debug)]
pub struct SystemBus<W: Write> {
    ram: Ram,
    uart: Uart<W>,
}
