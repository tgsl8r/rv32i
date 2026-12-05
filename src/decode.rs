//! The instruction decoder

use std::fmt;

/// An error type for failed instruction decodes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Not a valid instruction
    Illegal(u32),
    /// A valid instruction from an extension that is not implemented
    Unsupported(u32),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Illegal(word) => write!(f, "Illegal instruction {word:#010x}"),
            DecodeError::Unsupported(word) => write!(f, "Unsupported Instruction {word:#010x}"),
        }
    }
}

impl std::error::Error for DecodeError {}
