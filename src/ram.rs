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
}
