//! The instruction decoder

use crate::bits::{field, sext};
use crate::reg::Reg;
use std::fmt;

/// Extracts the opcode from a 32 bit instruction
fn opcode(word: u32) -> u32 {
    field(word, 6, 0)
}

/// Extracts the destination register ID from a 32 bit instruction
fn rd(word: u32) -> Reg {
    Reg::from_bits(field(word, 11, 7))
}

/// Extracts the funct3 field from a 32 bit instruction
fn funct3(word: u32) -> u32 {
    field(word, 14, 12)
}

/// Extracts the 1st source register ID from a 32 bit instruction
fn rs1(word: u32) -> Reg {
    Reg::from_bits(field(word, 19, 15))
}

/// Extracts the the 2nd source register ID from a 32 bit instruction
fn rs2(word: u32) -> Reg {
    Reg::from_bits(field(word, 24, 20))
}

/// Extracts the funct7 field from a 32 bit instruction
fn funct7(word: u32) -> u32 {
    field(word, 31, 25)
}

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
