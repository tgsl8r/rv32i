//! A system bus containing the entire memory map and routing to individual
//! devices.
use std::io::Write;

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

// Base device addresses must be multiples of 4.
const _: () = assert!(RAM_BASE.is_multiple_of(4) && UART_BASE.is_multiple_of(4));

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

/// The memory map as data; an array of regions.
const MAP: [Region; 2] = [
    Region { base: UART_BASE, size: UART_SIZE, target: Target::Uart },
    Region { base: RAM_BASE, size: RAM_SIZE, target: Target::Ram },
];

/// Returns the device that owns `addr` and the offset of `addr` inside it.
fn route(addr: u32) -> Option<(Target, u32)> {
    MAP.iter().find_map(|r| {
        let offset = addr.wrapping_sub(r.base);
        (offset < r.size).then_some((r.target, offset))
    })
}

/// System Bus containing an instance of every device.
#[derive(Debug)]
pub struct SystemBus<W: Write> {
    ram: Ram,
    uart: Uart<W>,
}

impl<W: Write> SystemBus<W> {
    /// Creates a bus with zeroed RAM and a UART that writes to `uart_out`.
    #[must_use]
    pub fn new(uart_out: W) -> SystemBus<W> {
        SystemBus { ram: Ram::new(RAM_SIZE as usize), uart: Uart::new(uart_out) }
    }

    /// The RAM, for inspection.
    #[must_use]
    pub fn ram(&self) -> &Ram {
        &self.ram
    }

    /// The UART, for inspecting its writer.
    #[must_use]
    pub fn uart(&self) -> &Uart<W> {
        &self.uart
    }

    /// Loads `image` at the start of RAM.
    ///
    /// # Errors
    ///
    /// Returns [`BusError::AccessFault`] if the image is larger than RAM.
    pub fn load_program(&mut self, image: &[u8]) -> Result<(), BusError> {
        self.ram
            .load_image(0, image)
            .map_err(|e| e.with_addr(RAM_BASE))
    }
}

impl<W: Write> Bus for SystemBus<W> {
    fn load(&mut self, addr: u32, width: Width) -> Result<u32, BusError> {
        match route(addr) {
            None => Err(BusError::AccessFault { addr, width }),
            Some((Target::Uart, offset)) => self.uart.load(offset, width),
            Some((Target::Ram, offset)) => self.ram.load(offset, width),
        }
        .map_err(|e| e.with_addr(addr))
    }

    fn store(&mut self, addr: u32, width: Width, value: u32) -> Result<(), BusError> {
        match route(addr) {
            None => Err(BusError::AccessFault { addr, width }),
            Some((Target::Uart, offset)) => self.uart.store(offset, width, value),
            Some((Target::Ram, offset)) => self.ram.store(offset, width, value),
        }
        .map_err(|e| e.with_addr(addr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bus() -> SystemBus<Vec<u8>> {
        SystemBus::new(Vec::new())
    }

    #[test]
    fn regions_do_not_overlap() {
        let ram_end = RAM_BASE
            .checked_add(RAM_SIZE)
            .expect("RAM fits in the address space");
        let uart_end = UART_BASE + UART_SIZE;
        assert!(uart_end <= RAM_BASE || ram_end <= UART_BASE);
    }

    #[test]
    fn ram_is_addressed_absolutely() {
        let mut bus = bus();
        bus.store(RAM_BASE + 8, Width::Word, 0xCAFE_F00D)
            .expect("store");
        assert_eq!(bus.load(RAM_BASE + 8, Width::Word), Ok(0xCAFE_F00D));
        assert_eq!(bus.load(RAM_BASE, Width::Word), Ok(0));
        // The same offset without the base is not RAM.
        assert_eq!(
            bus.load(8, Width::Word),
            Err(BusError::AccessFault { addr: 8, width: Width::Word })
        );
    }

    #[test]
    fn the_first_and_last_bytes_of_ram_work_and_the_next_ones_do_not() {
        let mut bus = bus();
        let last_word = RAM_BASE + RAM_SIZE - 4;
        let last_byte = RAM_BASE + RAM_SIZE - 1;
        bus.store(RAM_BASE, Width::Byte, 0x11).expect("first byte");
        bus.store(last_word, Width::Word, 0x2222_2222)
            .expect("last word");
        assert_eq!(bus.load(RAM_BASE, Width::Byte), Ok(0x11));
        assert_eq!(bus.load(last_byte, Width::Byte), Ok(0x22));
        for addr in [RAM_BASE - 1, RAM_BASE + RAM_SIZE] {
            assert_eq!(
                bus.load(addr, Width::Byte),
                Err(BusError::AccessFault { addr, width: Width::Byte }),
                "{addr:#x}"
            );
        }
    }

    #[test]
    fn unmapped_addresses_fault_and_report_the_address_that_was_used() {
        let mut bus = bus();
        let addrs = [
            0,
            0x0FFF_FFFC,
            UART_BASE + UART_SIZE,
            0x7FFF_FFFC,
            u32::MAX - 3,
        ];
        for addr in addrs {
            for width in [Width::Byte, Width::Word] {
                let expected = BusError::AccessFault { addr, width };
                assert_eq!(
                    bus.load(addr, width),
                    Err(expected),
                    "load {width} at {addr:#x}"
                );
                assert_eq!(
                    bus.store(addr, width, 1),
                    Err(expected),
                    "store {width} at {addr:#x}"
                );
            }
        }
    }

    #[test]
    fn errors_from_devices_carry_absolute_addresses() {
        let mut bus = bus();
        // RAM, misaligned.
        assert_eq!(
            bus.load(RAM_BASE + 2, Width::Word),
            Err(BusError::Misaligned { addr: RAM_BASE + 2, width: Width::Word })
        );
        // UART, wrong offset and wrong direction.
        assert_eq!(
            bus.store(UART_BASE + 4, Width::Byte, 1),
            Err(BusError::AccessFault { addr: UART_BASE + 4, width: Width::Byte })
        );
        assert_eq!(
            bus.load(UART_BASE, Width::Byte),
            Err(BusError::AccessFault { addr: UART_BASE, width: Width::Byte })
        );
    }

    #[test]
    fn bytes_stored_to_the_uart_are_captured() {
        let mut bus = bus();
        for byte in b"OK" {
            bus.store(UART_BASE, Width::Byte, u32::from(*byte))
                .expect("store");
        }
        assert_eq!(bus.uart().writer(), b"OK");
    }

    #[test]
    fn fetch_works_in_ram_and_nowhere_else() {
        let mut bus = bus();
        bus.store(RAM_BASE + 4, Width::Word, 0x0031_00B3)
            .expect("store");
        assert_eq!(bus.fetch(RAM_BASE + 4), Ok(0x0031_00B3));
        assert_eq!(
            bus.fetch(0),
            Err(BusError::AccessFault { addr: 0, width: Width::Word })
        );
        assert_eq!(
            bus.fetch(UART_BASE),
            Err(BusError::AccessFault { addr: UART_BASE, width: Width::Word })
        );
    }

    #[test]
    fn a_loaded_program_can_be_read_back_as_le_words() {
        let mut bus = bus();
        bus.load_program(&[0xB3, 0x00, 0x31, 0x00, 0x73, 0x00, 0x00, 0x00])
            .expect("fits");
        assert_eq!(bus.load(RAM_BASE, Width::Word), Ok(0x0031_00B3));
        assert_eq!(bus.load(RAM_BASE + 4, Width::Word), Ok(0x0000_0073));
    }

    #[test]
    fn a_program_must_fit_in_ram() {
        let mut bus = bus();
        let exact = vec![0xAA; RAM_SIZE as usize];
        assert_eq!(bus.load_program(&exact), Ok(()));

        let mut bus = self::bus();
        let too_big = vec![0xFF; RAM_SIZE as usize + 1];
        assert_eq!(
            bus.load_program(&too_big),
            Err(BusError::AccessFault { addr: RAM_BASE, width: Width::Byte })
        );
        assert_eq!(
            bus.load(RAM_BASE, Width::Word),
            Ok(0),
            "a failed load changes nothing"
        );
    }
}
