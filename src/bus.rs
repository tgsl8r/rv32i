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
        }
    }
}
