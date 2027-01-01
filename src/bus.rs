//! Bus is a trait that should be implemented by every device the CPU can read
//! or write to. This includes memory and memory mapped peripherals.

use std::fmt;
use std::ops::Range;

/// A device the CPU can load from and store to (memory,peripheral,erc).
/// Every `Bus` has its own address space, starting at 0.
pub trait Bus {
    /// Reads `width` bytes at `addr` and returns them zero-extended to 32 bits.
    ///
    /// # Errors
    ///
    /// Returns a [`BusError`] if the access is misaligned, unmapped or fails.
    fn load(&mut self, addr: u32, width: Width) -> Result<u32, BusError>;

    /// Writes the low `width` bytes of `value` at `addr`.
    ///
    /// # Errors
    ///
    /// Returns a [`BusError`] if the access is misaligned, unmapped or fails.
    fn store(&mut self, addr: u32, width: Width, value: u32) -> Result<(), BusError>;

    /// Reads the instruction word at `pc`.
    ///
    /// # Errors
    ///
    /// Returns a [`BusError`] if the word cannot be loaded.
    fn fetch(&mut self, pc: u32) -> Result<u32, BusError> {
        self.load(pc, Width::Word)
    }
}

/// The size of a memory access
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    /// One byte
    Byte,
    /// Two bytes or a halfword
    Half,
    /// Four bytes or a word
    Word,
}

impl Width {
    /// The number of bytes this width includes
    #[must_use]
    pub const fn bytes(self) -> u32 {
        match self {
            Width::Byte => 1,
            Width::Half => 2,
            Width::Word => 4,
        }
    }
}

impl fmt::Display for Width {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Width::Byte => write!(f, "byte"),
            Width::Half => write!(f, "halfword"),
            Width::Word => write!(f, "word"),
        }
    }
}

/// Return a range derived from an offset + a width or None if overflows
pub fn byte_range(offset: u32, width: Width) -> Option<Range<usize>> {
    let start = offset as usize;
    let end = start.checked_add(width.bytes() as usize)?;
    Some(start..end)
}

/// Checks that `addr` is a multiple of the access width.
/// Hardware actually does `addr & (width.bytes() - 1)`
/// but we can just modulo
///
/// # Errors
///
/// Returns [`BusError::Misaligned`] if it is not.
pub fn check_alignment(addr: u32, width: Width) -> Result<(), BusError> {
    match addr % width.bytes() {
        0 => Ok(()),
        _ => Err(BusError::Misaligned { addr, width }),
    }
}

/// Error thrown when bus access fails
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BusError {
    /// The address is not a multiple of the access width
    Misaligned {
        /// The access address
        addr: u32,
        /// The access width
        width: Width,
    },
    /// Nothing is mapped at the address or access runs past the end of what is
    /// mapped
    AccessFault {
        /// The access address
        addr: u32,
        /// The access width
        width: Width,
    },
    /// The host refused an operation on behalf of the guest, must be
    /// differentiated from a guest error
    HostIo {
        /// The device-relative address of the access.
        addr: u32,
        /// What kind of host error it was.
        kind: std::io::ErrorKind,
    },
}

impl BusError {
    #[must_use]
    /// Returns the same error with addr changed. e.g corrected for device
    /// offset
    pub fn with_addr(self, new_addr: u32) -> BusError {
        match self {
            BusError::Misaligned { addr: _, width } => {
                BusError::Misaligned { addr: new_addr, width }
            }
            BusError::AccessFault { addr: _, width } => {
                BusError::AccessFault { addr: new_addr, width }
            }
            BusError::HostIo { addr: _, kind } => BusError::HostIo { addr: new_addr, kind },
        }
    }
}

impl fmt::Display for BusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BusError::Misaligned { addr, width } => {
                write!(f, "Access misaligned; address:{addr:#010x}, width:{width}")
            }
            BusError::AccessFault { addr, width } => {
                write!(f, "Access fault; address:{addr:#010x}, width:{width}")
            }
            BusError::HostIo { addr, kind } => {
                write!(f, "Host I/O error ({kind}); address:{addr:#010x}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_cover_one_two_and_four_bytes() {
        assert_eq!(Width::Byte.bytes(), 1);
        assert_eq!(Width::Half.bytes(), 2);
        assert_eq!(Width::Word.bytes(), 4);
    }

    #[test]
    fn errors_mention_the_address_and_the_kind_of_failure() {
        let misaligned = BusError::Misaligned { addr: 0x8000_0002, width: Width::Word }.to_string();
        assert!(misaligned.contains("misaligned"), "{misaligned}");
        assert!(misaligned.contains("word"), "{misaligned}");
        assert!(misaligned.contains("0x80000002"), "{misaligned}");

        let fault = BusError::AccessFault { addr: 0x10, width: Width::Byte }.to_string();
        assert!(fault.contains("Access fault"), "{fault}");
        assert!(fault.contains("byte"), "{fault}");
        assert!(fault.contains("0x00000010"), "{fault}");
    }

    /// A test Bus: remembers the last load it was asked for, can't store.
    struct TestBus {
        last_load: Option<(u32, Width)>,
    }

    impl Bus for TestBus {
        fn load(&mut self, addr: u32, width: Width) -> Result<u32, BusError> {
            self.last_load = Some((addr, width));
            Ok(0xDEAD_BEEF)
        }

        fn store(&mut self, addr: u32, width: Width, _value: u32) -> Result<(), BusError> {
            Err(BusError::AccessFault { addr, width })
        }
    }

    #[test]
    fn fetch_is_a_word_load() {
        let mut recorder = TestBus { last_load: None };
        assert_eq!(recorder.fetch(0x100), Ok(0xDEAD_BEEF));
        assert_eq!(recorder.last_load, Some((0x100, Width::Word)));
    }

    #[test]
    fn alignment_follows_the_width() {
        // (address, width, aligned?)
        let cases = [
            (0, Width::Byte, true),
            (1, Width::Byte, true),
            (3, Width::Byte, true),
            (u32::MAX, Width::Byte, true),
            (0, Width::Half, true),
            (1, Width::Half, false),
            (2, Width::Half, true),
            (3, Width::Half, false),
            (0xFFFF_FFFE, Width::Half, true),
            (0, Width::Word, true),
            (1, Width::Word, false),
            (2, Width::Word, false),
            (3, Width::Word, false),
            (4, Width::Word, true),
            (0xFFFF_FFFC, Width::Word, true),
            (0xFFFF_FFFD, Width::Word, false),
        ];
        for (addr, width, aligned) in cases {
            let expected = if aligned {
                Ok(())
            } else {
                Err(BusError::Misaligned { addr, width })
            };
            assert_eq!(
                check_alignment(addr, width),
                expected,
                "{width} at {addr:#x}"
            );
        }
    }

    #[test]
    fn a_misaligned_error_carries_the_address_and_width() {
        assert_eq!(
            check_alignment(0x1002, Width::Word),
            Err(BusError::Misaligned { addr: 0x1002, width: Width::Word })
        );
    }

    #[test]
    fn with_addr_changes_only_the_address() {
        let width = Width::Half;
        assert_eq!(
            BusError::Misaligned { addr: 1, width }.with_addr(9),
            BusError::Misaligned { addr: 9, width }
        );
        assert_eq!(
            BusError::AccessFault { addr: 1, width }.with_addr(9),
            BusError::AccessFault { addr: 9, width }
        );
        let kind = std::io::ErrorKind::BrokenPipe;
        assert_eq!(
            BusError::HostIo { addr: 1, kind }.with_addr(9),
            BusError::HostIo { addr: 9, kind }
        );
    }
}
