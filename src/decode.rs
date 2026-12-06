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

#[cfg(test)]
mod test {

    use super::*;
    use crate::reg::test_reg;

    #[test]
    fn simple_extractors_known_words() {
        struct Case {
            word: u32,
            opcode: u32,
            rd: Reg,
            funct3: u32,
            rs1: Reg,
            rs2: Reg,
            funct7: u32,
        }

        let cases = [
            // sub x5, x6, x7
            Case {
                word: 0x407302B3,
                opcode: 0x33,
                rd: test_reg(5),
                funct3: 0,
                rs1: test_reg(6),
                rs2: test_reg(7),
                funct7: 0x20,
            },
            // TODO: Add more real world cases
        ];

        for case in cases {
            let word = case.word;
            assert_eq!(opcode(word), case.opcode, "opcode of {word:#010x}");
            assert_eq!(rd(word), case.rd, "rd of {word:#010x}");
            assert_eq!(funct3(word), case.funct3, "funct3 of {word:#010x}");
            assert_eq!(rs1(word), case.rs1, "rs1 of {word:#010x}");
            assert_eq!(rs2(word), case.rs2, "rs2 of {word:#010x}");
            assert_eq!(funct7(word), case.funct7, "funct7 of {word:#010x}");
        }
    }
}
