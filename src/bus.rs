use std::fmt;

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
        todo!()
    }
}
