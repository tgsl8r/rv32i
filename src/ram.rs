use crate::bus::{BusError, Width, byte_range};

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
}
