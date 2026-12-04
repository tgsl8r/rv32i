//! Type and methods for representing registers

use std::fmt;
use crate::bits;

/// Represents a register
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reg(u8);

impl Reg {
    /// Total number of registers
    pub const COUNT: usize = 32;

    /// Constructs a Reg from a u8 0..=31
    pub fn new(n: u8) -> Option<Reg> {
        (n <= 31).then_some(Reg(n))
    }

    /// Constructs a register from the low 5 bits of a u32
    pub fn from_bits(bits: u32) -> Reg {
        let low_five: u8 = bits::field(bits, 5, 0) as u8;
        Reg(low_five)
    }

    /// Returns the position of this register in the CPU register array
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "register x{}; {}", self.index(), ABI_NAMES[self.index()])
    }
}
