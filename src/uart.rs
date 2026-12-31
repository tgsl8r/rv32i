//! A write-only serial port simulation on the system bus.
//! Uart implements Bus and takes a generic writer object that is written to on
//! store.
use std::io::Write;

use crate::bus::{Bus, BusError, Width};

/// A write-only serial port. Any byte stored at offset 0 is sent to the
/// enclosed `writer`.
#[derive(Debug)]
pub struct Uart<W: Write> {
    writer: W,
}

impl<W: Write> Uart<W> {
    /// Creates a UART device that sends its output to the submitted `writer`.
    #[must_use]
    pub fn new(writer: W) -> Uart<W> {
        Uart { writer }
    }

    /// The writer, for inspecting what has been sent.
    #[must_use]
    pub fn writer(&self) -> &W {
        &self.writer
    }

    /// Takes the writer back out.
    #[must_use]
    pub fn into_writer(self) -> W {
        self.writer
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

    #[test]
    fn stored_bytes_reach_the_writer_in_order() {
        let mut uart = Uart::new(Vec::new());
        for byte in b"hi\n" {
            uart.store(0, Width::Byte, u32::from(*byte)).expect("store");
        }
        assert_eq!(uart.into_writer(), b"hi\n");
    }

    #[test]
    fn only_the_low_byte_of_the_value_is_sent() {
        let mut uart = Uart::new(Vec::new());
        uart.store(0, Width::Byte, 0x1234_5641).expect("store");
        assert_eq!(uart.writer(), b"A");
    }
}
