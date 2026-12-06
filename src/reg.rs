//! Type and methods for representing registers

use crate::bits;
use std::fmt;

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
        let low_five: u8 = bits::field(bits, 4, 0) as u8;
        Reg(low_five)
    }

    /// Returns the position of this register in the CPU register array
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl fmt::Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "x{}; {}", self.index(), ABI_NAMES[self.index()])
    }
}

/// A list of the mnemonic register ABI_NAMES. Docmuented in the RISC-V
/// reference at [Register Convention](https://docs.riscv.org/reference/abi/v1.0/riscv-cc-register-convention.html)
const ABI_NAMES: [&str; Reg::COUNT] = [
    "zero", // x0:  Hardwired zero, cannot be changed
    "ra",   // x1:  Return address
    "sp",   // x2:  Stack pointer
    "gp",   // x3:  Global pointer, not allocatable
    "tp",   // x4:  Thread pointer, not allocatable
    "t0",   // x5:  Temporary
    "t1",   // x6:  Temporary
    "t2",   // x7:  Temporary
    "s0",   // x8:  Callee-saved register (can serve as frame pointer)
    "s1",   // x9:  Callee-saved register
    "a0",   // x10: Argument register
    "a1",   // x11: Argument register
    "a2",   // x12: Argument register
    "a3",   // x13: Argument register
    "a4",   // x14: Argument register
    "a5",   // x15: Argument register
    "a6",   // x16: Argument register
    "a7",   // x17: Argument register
    "s2",   // x18: Callee-saved register
    "s3",   // x19: Callee-saved register
    "s4",   // x20: Callee-saved register
    "s5",   // x21: Callee-saved register
    "s6",   // x22: Callee-saved register
    "s7",   // x23: Callee-saved register
    "s8",   // x24: Callee-saved register
    "s9",   // x25: Callee-saved register
    "s10",  // x26: Callee-saved register
    "s11",  // x27: Callee-saved register
    "t3",   // x28: Temporary
    "t4",   // x29: Temporary
    "t5",   // x30: Temporary
    "t6",   // x31: Temporary
];

#[cfg(test)]
pub(crate) fn test_reg(n: u8) -> Reg {
    Reg::new(n).expect("test register out of range")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn new_accepts_every_valid_register_number() {
        for n in 0..32u8 {
            assert!(Reg::new(n).is_some(), "x{n} should be valid");
        }
    }

    #[test]
    fn new_rejects_numbers_past_the_last_register() {
        assert_eq!(Reg::new(32), None);
        assert_eq!(Reg::new(33), None);
        assert_eq!(Reg::new(255), None);
    }

    #[test]
    fn from_bits_matches_new_for_every_valid_number() {
        for n in 0..32u8 {
            assert_eq!(Reg::from_bits(u32::from(n)), test_reg(n));
        }
    }

    #[test]
    fn from_bits_keeps_only_the_low_five_bits() {
        assert_eq!(Reg::from_bits(32), test_reg(0));
        assert_eq!(Reg::from_bits(33), test_reg(1));
        assert_eq!(Reg::from_bits(0xFFFF_FFE0), test_reg(0));
        assert_eq!(Reg::from_bits(0xFFFF_FFFF), test_reg(31));
    }

    #[test]
    fn from_bits_always_yields_a_usable_index() {
        // Whatever the input, the index must be safe for a [_; 32] array.
        let samples = [0, 1, 31, 32, 63, 64, 0x8000_0000, 0xDEAD_BEEF, u32::MAX];
        for bits in samples {
            assert!(
                Reg::from_bits(bits).index() < Reg::COUNT,
                "bits = {bits:#x}"
            );
        }
    }

    #[test]
    fn index_returns_the_register_number() {
        assert_eq!(test_reg(0).index(), 0);
        assert_eq!(test_reg(1).index(), 1);
        assert_eq!(test_reg(31).index(), 31);
    }

    #[test]
    fn index_round_trips_through_new() {
        for n in 0..32u8 {
            assert_eq!(test_reg(n).index(), usize::from(n));
        }
    }

    #[test]
    fn abi_name_table_has_one_unique_entry_per_register() {
        assert_eq!(ABI_NAMES.len(), Reg::COUNT);
        let unique: HashSet<_> = ABI_NAMES.iter().collect();
        assert_eq!(unique.len(), Reg::COUNT, "duplicate ABI name in the table");
    }

    #[test]
    fn display_uses_abi_names_at_the_boundaries_of_each_group() {
        let expected = [
            (0, "x0; zero"),
            (1, "x1; ra"),
            (2, "x2; sp"),
            (3, "x3; gp"),
            (4, "x4; tp"),
            (5, "x5; t0"),
            (7, "x7; t2"),
            (8, "x8; s0"),
            (9, "x9; s1"),
            (10, "x10; a0"),
            (17, "x17; a7"),
            (18, "x18; s2"),
            (27, "x27; s11"),
            (28, "x28; t3"),
            (31, "x31; t6"),
        ];
        for (n, name) in expected {
            assert_eq!(test_reg(n).to_string(), name, "x{n}");
        }
    }

    #[test]
    fn display_works_with_format_macros() {
        assert_eq!(format!("{}", test_reg(10)), "x10; a0");
        assert_eq!(
            format!("{} <- {}", test_reg(1), test_reg(2)),
            "x1; ra <- x2; sp"
        );
    }

    #[test]
    fn registers_compare_by_number() {
        assert_eq!(test_reg(5), test_reg(5));
        assert_ne!(test_reg(5), test_reg(6));
    }

    #[test]
    fn registers_are_copy() {
        let a = test_reg(7);
        let b = a; // would be a move error without Copy
        assert_eq!(a, b);
    }

    #[test]
    fn debug_output_names_the_type() {
        assert!(format!("{:?}", test_reg(3)).contains("Reg"));
    }
}
