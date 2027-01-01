//! Ram is a block of general purpose read/write memory which implements Bus for
//! usage by the CPU.

use crate::bus::{Bus, BusError, Width, byte_range, check_alignment};

/// A block of zero-initialised bytes.
#[derive(Debug, Clone)]
pub struct Ram {
    bytes: Vec<u8>,
}

impl Ram {
    /// Creates `size` bytes of zeroed RAM.
    #[must_use]
    pub fn new(size: usize) -> Ram {
        let bytes = vec![0; size];
        Ram { bytes }
    }

    /// The number of bytes.
    #[must_use]
    pub fn size(&self) -> usize {
        self.bytes.len()
    }

    /// The bytes an access of `width` at `offset` covers.
    fn slice(&self, offset: u32, width: Width) -> Result<&[u8], BusError> {
        let fault = BusError::AccessFault { addr: offset, width };
        let range = byte_range(offset, width).ok_or(fault)?;
        self.bytes.get(range).ok_or(fault)
    }

    /// The bytes an access of `width` at `offset` covers, mutable for writing
    fn slice_mut(&mut self, offset: u32, width: Width) -> Result<&mut [u8], BusError> {
        let fault = BusError::AccessFault { addr: offset, width };
        let range = byte_range(offset, width).ok_or(fault)?;
        self.bytes.get_mut(range).ok_or(fault)
    }

    /// Copies `image` into RAM starting at `offset`.
    ///
    /// # Errors
    ///
    /// Returns [`BusError::AccessFault`] and writes nothing if the image does
    /// not fit.
    pub fn load_image(&mut self, offset: u32, image: &[u8]) -> Result<(), BusError> {
        let fault = BusError::AccessFault { addr: offset, width: Width::Byte };
        let start = offset as usize;
        let end = start.checked_add(image.len()).ok_or(fault)?;
        let destination = self.bytes.get_mut(start..end).ok_or(fault)?;
        destination.copy_from_slice(image);
        Ok(())
    }
}

impl Bus for Ram {
    fn load(&mut self, addr: u32, width: Width) -> Result<u32, BusError> {
        check_alignment(addr, width)?;
        let mut buffer = [0u8; 4];
        let source = self.slice(addr, width)?;
        buffer[..source.len()].copy_from_slice(source);
        Ok(u32::from_le_bytes(buffer))
    }

    fn store(&mut self, addr: u32, width: Width, value: u32) -> Result<(), BusError> {
        check_alignment(addr, width)?;
        let destination = self.slice_mut(addr, width)?;
        destination.copy_from_slice(&value.to_le_bytes()[..destination.len()]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_returns_the_requested_bytes() {
        let mut ram = Ram::new(8);
        ram.bytes[2..6].copy_from_slice(&[10, 20, 30, 40]);
        assert_eq!(ram.slice(2, Width::Byte), Ok(&[10][..]));
        assert_eq!(ram.slice(2, Width::Half), Ok(&[10, 20][..]));
        assert_eq!(ram.slice(2, Width::Word), Ok(&[10, 20, 30, 40][..]));
    }

    #[test]
    fn slice_errors_on_bad_ranges() {
        let ram = Ram::new(8);
        assert!(ram.slice(7, Width::Byte).is_ok());
        assert!(ram.slice(6, Width::Half).is_ok());
        assert!(ram.slice(4, Width::Word).is_ok());
        let cases = [
            (8, Width::Byte),
            (7, Width::Half),
            (6, Width::Word),
            (u32::MAX, Width::Byte),
            (0xFFFF_FFFC, Width::Word),
        ];
        for (addr, width) in cases {
            assert_eq!(
                ram.slice(addr, width),
                Err(BusError::AccessFault { addr, width }),
                "{width} at {addr:#x}"
            );
        }
    }

    #[test]
    fn slice_mut_follows_the_same_rules() {
        let mut ram = Ram::new(8);
        assert_eq!(ram.slice_mut(4, Width::Word).map(|s| s.len()), Ok(4));
        assert_eq!(
            ram.slice_mut(6, Width::Word).map(|s| s.len()),
            Err(BusError::AccessFault { addr: 6, width: Width::Word })
        );
    }

    #[test]
    fn new_ram_is_zeroed_and_correct_size() {
        let mut ram = Ram::new(16);
        assert_eq!(ram.size(), 16);
        for addr in (0..16).step_by(4) {
            assert_eq!(ram.load(addr, Width::Word), Ok(0), "word at {addr}");
        }
    }

    #[test]
    fn a_stored_word_is_little_endian() {
        let mut ram = Ram::new(8);
        ram.store(0, Width::Word, 0x1122_3344).expect("store");
        // (address, contents)
        let expected = [(0, 0x44), (1, 0x33), (2, 0x22), (3, 0x11)];
        for (addr, byte) in expected {
            assert_eq!(ram.load(addr, Width::Byte), Ok(byte), "byte at {addr}");
        }
        assert_eq!(ram.load(0, Width::Half), Ok(0x3344));
        assert_eq!(ram.load(2, Width::Half), Ok(0x1122));
    }

    #[test]
    fn a_loaded_word_is_little_endian() {
        let mut ram = Ram::new(8);
        ram.bytes[0..4].copy_from_slice(&[0xB3, 0x00, 0x31, 0x00]); // add ra, sp, gp
        assert_eq!(ram.load(0, Width::Word), Ok(0x0031_00B3));
    }

    #[test]
    fn stores_truncate_value_to_correct_width() {
        let mut ram = Ram::new(8);
        ram.store(1, Width::Byte, 0xAABB_CCDD).expect("store");
        assert_eq!(ram.load(0, Width::Word), Ok(0x0000_DD00));
        ram.store(4, Width::Half, 0xAABB_CCDD).expect("store");
        assert_eq!(ram.load(4, Width::Word), Ok(0x0000_CCDD));
    }

    #[test]
    fn loads_are_zero_extended() {
        let mut ram = Ram::new(8);
        ram.store(0, Width::Word, 0x8000_0080).expect("store");
        assert_eq!(ram.load(0, Width::Byte), Ok(0x80)); // not 0xFFFF_FF80
        assert_eq!(ram.load(2, Width::Half), Ok(0x8000)); // not 0xFFFF_8000
    }

    #[test]
    fn every_width_round_trips() {
        let cases = [
            (Width::Byte, 0xAB),
            (Width::Half, 0xBEEF),
            (Width::Word, 0xDEAD_BEEF),
        ];
        for (width, value) in cases {
            let mut ram = Ram::new(16);
            ram.store(8, width, value).expect("store");
            assert_eq!(ram.load(8, width), Ok(value), "{width}");
        }
    }

    #[test]
    fn misaligned_accesses_fail() {
        let mut ram = Ram::new(16);
        ram.store(0, Width::Word, 0x1122_3344).expect("store");
        for (addr, width) in [(1, Width::Word), (2, Width::Word), (3, Width::Half)] {
            let error = BusError::Misaligned { addr, width };
            assert_eq!(ram.load(addr, width), Err(error), "load {width} at {addr}");
            assert_eq!(
                ram.store(addr, width, 0xFFFF_FFFF),
                Err(error),
                "store {width} at {addr}"
            );
        }
        assert_eq!(ram.load(0, Width::Word), Ok(0x1122_3344));
        assert_eq!(ram.load(4, Width::Word), Ok(0));
    }

    #[test]
    fn single_bytes_are_never_misaligned() {
        let mut ram = Ram::new(4);
        for addr in 0..4 {
            ram.store(addr, Width::Byte, addr + 1).expect("store");
        }
        assert_eq!(ram.load(0, Width::Word), Ok(0x0403_0201));
    }

    #[test]
    fn alignment_is_reported_before_range() {
        let mut ram = Ram::new(8);
        assert_eq!(
            ram.load(9, Width::Word),
            Err(BusError::Misaligned { addr: 9, width: Width::Word })
        );
        assert_eq!(
            ram.load(8, Width::Word),
            Err(BusError::AccessFault { addr: 8, width: Width::Word })
        );
    }

    #[test]
    fn load_image_accepts_an_exact_fit_and_rejects_anything_longer_without_writing() {
        let mut ram = Ram::new(4);
        ram.load_image(0, &[9, 9, 9, 9]).expect("exact fit");
        assert_eq!(ram.bytes, [9, 9, 9, 9]);

        let mut ram = Ram::new(4);
        // Bad address
        assert!(ram.load_image(u32::MAX, &[1, 2]).is_err());
        // Too big
        assert_eq!(
            ram.load_image(2, &[1, 2, 3]),
            Err(BusError::AccessFault { addr: 2, width: Width::Byte })
        );
        assert_eq!(
            ram.load_image(0, &[1, 2, 3, 4, 5]),
            Err(BusError::AccessFault { addr: 0, width: Width::Byte })
        );
        assert_eq!(ram.bytes, [0, 0, 0, 0]);
    }

    #[test]
    fn load_image_copies_bytes_at_the_offset() {
        let mut ram = Ram::new(8);
        ram.load_image(2, &[1, 2, 3]).expect("fits");
        assert_eq!(ram.bytes, [0, 0, 1, 2, 3, 0, 0, 0]);
    }
}
