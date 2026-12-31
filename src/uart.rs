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

impl<W: Write> Bus for Uart<W> {
    fn load(&mut self, addr: u32, width: Width) -> Result<u32, BusError> {
        Err(BusError::AccessFault { addr, width })
    }

    fn store(&mut self, addr: u32, width: Width, value: u32) -> Result<(), BusError> {
        if addr != 0 || width != Width::Byte {
            return Err(BusError::AccessFault { addr, width });
        }
        self.writer
            .write_all(&[value as u8])
            .map_err(|e| BusError::HostIo { addr, kind: e.kind() })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

    /// A writer that always fails
    struct BrokenPipe;

    impl Write for BrokenPipe {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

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

    #[test]
    fn everything_else_is_an_access_fault_and_sends_nothing() {
        let mut uart = Uart::new(Vec::new());
        let stores = [
            (0, Width::Half),
            (0, Width::Word),
            (1, Width::Byte),
            (4, Width::Byte),
        ];
        for (addr, width) in stores {
            assert_eq!(
                uart.store(addr, width, 0x41),
                Err(BusError::AccessFault { addr, width }),
                "store {width} at {addr}"
            );
        }
        for (addr, width) in [(0, Width::Byte), (0, Width::Word), (1, Width::Byte)] {
            assert_eq!(
                uart.load(addr, width),
                Err(BusError::AccessFault { addr, width }),
                "load {width} at {addr}"
            );
        }
        assert!(uart.writer().is_empty());
    }

    #[test]
    fn a_failing_writer_is_a_host_error() {
        let mut uart = Uart::new(BrokenPipe);
        assert_eq!(
            uart.store(0, Width::Byte, 0x41),
            Err(BusError::HostIo { addr: 0, kind: io::ErrorKind::BrokenPipe })
        );
    }
}
