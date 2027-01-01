//! # RV32I instructions
//!
//! Definitions of the RV32I base integer instructions. Each variant holds
//! the operation identifier and fields extracted from the instruction (register
//! ids and immediates).
//!
//! `rd` is the destination register, `rs1` and `rs2` are source registers,
//! `imm` is an immediate (an operand extracted from the instruction word,
//! sign-extended to 32 bits before use).
//!
//! ## Register-register ALU (R-type): `rd = rs1 op rs2`
//!
//! - `add`, `sub`: wrapping addition and subtraction.
//! - `and`, `or`, `xor`: bitwise operations.
//! - `sll`, `srl`, `sra`: shift left, logical shift right (fills with 0),
//!   arithmetic shift right (fills with the sign bit). The low 5 bits of `rs2`
//!   give the shift amount.
//! - `slt`, `sltu`: set `rd` to 1 if `rs1 < rs2` (signed or unsigned),
//!   otherwise 0.
//!
//! ## Register-immediate ALU (I-type): `rd = rs1 op imm`
//!
//! The same operations with a 12-bit immediate (-2048 to 2047) in place of
//! `rs2`: `addi`, `andi`, `ori`, `xori`, `slti`, `sltiu`. Subtract using `addi`
//! with a negative immediate.
//!
//! ## Loads (I-type): `rd = memory[rs1 + imm]`
//!
//! - `lw` loads 32 bits, `lh` 16 bits, `lb` 8 bits. `lh` and `lb` sign-extend.
//! - `lhu` and `lbu` zero-extend instead.
//!
//! ## Stores (S-type): `memory[rs1 + imm] = rs2`
//!
//! - `sw`, `sh`, `sb` write the low 32, 16 or 8 bits of `rs2`.
//!
//! ## Upper immediates (U-type)
//!
//! Upper types help to build 32 bit values from immediates which are always
//! smaller by inserting its immediate into the high 20 bits of a register which
//! you can then add to.
//!
//! - `lui rd, imm`: `rd = imm << 12`. The immediate is the upper 20 bits of a
//!   value.
//! - `auipc rd, imm`: `rd = pc + (imm << 12)`. Used to build pc-relative
//!   addresses.
//!
//! ## Branches (B-type) and jumps (`jal`, `jalr`)
//!
//! ### Branches: conditional
//!
//! ```text
//! beq  rs1, rs2, label    if rs1 == rs2
//! bne  rs1, rs2, label    if rs1 != rs2
//! blt  rs1, rs2, label    if rs1 <  rs2  (signed)
//! bge  rs1, rs2, label    if rs1 >= rs2  (signed)
//! bltu rs1, rs2, label    if rs1 <  rs2  (unsigned)
//! bgeu rs1, rs2, label    if rs1 >= rs2  (unsigned)
//! ```
//!
//! - If the condition is true then `pc = pc + offset` where offset is label
//!   address - instruction address; otherwise execution falls through to to the
//!   default `pc + 4`.
//!
//! ### Jumps: unconditional
//!
//! - `jal rd, offset`: `rd = pc + 4` (the return address), then `pc = pc +
//!   offset`. With `rd = ra` it is a function call; with `rd = x0` it is a
//!   plain jump (`j label`).
//! - `jalr rd, imm(rs1)`: `target = (rs1 + imm) & !1`, `rd = pc + 4`, `pc =
//!   target`. The destination comes from a register, so it is used for returns
//!   (`ret` = `jalr x0, 0(ra)`), indirect calls, and far calls (`call` = `auipc
//!   ra, hi` + `jalr ra, lo(ra)`).
//!
//! ## System
//!
//! - `ecall`: request a service from the environment. In this simulator this
//!   used for exit and simple I/O.
//! - `ebreak`: debugger breakpoint
//! - `fence`: orders memory accesses, a no-op on a single core.

use core::fmt;

use crate::reg::Reg;

/// ALU Operations perform arithmetic and logic operations.
/// `a` is `rs1`. `b` is `rs2` for [`Instr::AluReg`] and `imm` for
/// [`Instr::AluImm`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AluOp {
    /// `rd = a + b`
    Add,
    /// `rd = a - b`. Register form only: there is no `subi`
    Sub,
    /// `rd = a << (b & 31)`. Logical left shift, zeros shifted in.
    Sll,
    /// `rd = (a as i32) < (b as i32)` as 0 or 1. Signed comparison.
    Slt,
    /// `rd = a < b` as 0 or 1. Unsigned comparison.
    Sltu,
    /// `rd = a ^ b`
    Xor,
    /// `rd = a >> (b & 31)`. Logical right shift, zeros shifted in.
    Srl,
    /// `rd = (a as i32) >> (b & 31)`. Arithmetic right shift.
    Sra,
    /// `rd = a | b`
    Or,
    /// `rd = a & b`
    And,
}

impl AluOp {
    /// Returns the mnemonic name of each reg operation
    pub fn mnemonic(self) -> &'static str {
        match self {
            AluOp::Add => "add",
            AluOp::Sub => "sub",
            AluOp::Sll => "sll",
            AluOp::Slt => "slt",
            AluOp::Sltu => "sltu",
            AluOp::Xor => "xor",
            AluOp::Srl => "srl",
            AluOp::Sra => "sra",
            AluOp::Or => "or",
            AluOp::And => "and",
        }
    }

    /// Returns the mnemonic name of each imm operation
    pub fn mnemonic_imm(self) -> &'static str {
        match self {
            AluOp::Add => "addi",
            AluOp::Sub => todo!(),
            AluOp::Sll => "slli",
            AluOp::Slt => "slti",
            AluOp::Sltu => "sltiu",
            AluOp::Xor => "xori",
            AluOp::Srl => "srli",
            AluOp::Sra => "srai",
            AluOp::Or => "ori",
            AluOp::And => "andi",
        }
    }
}

/// Load Operations load from memory
/// where `addr = regs[rs1] + imm`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadOp {
    /// `rd = sext(mem8[addr])`
    Lb,
    /// `rd = sext(mem16[addr])`
    Lh,
    /// `rd = mem32[addr]`
    Lw,
    /// `rd = zext(mem8[addr])`
    Lbu,
    /// `rd = zext(mem16[addr])`
    Lhu,
}

impl LoadOp {
    /// Returns the mnemonic name of each load operation
    pub fn mnemonic(self) -> &'static str {
        match self {
            LoadOp::Lb => "lb",
            LoadOp::Lh => "lh",
            LoadOp::Lw => "lw",
            LoadOp::Lbu => "lbu",
            LoadOp::Lhu => "lhu",
        }
    }
}

/// Store Operations write to memory
/// where `addr = regs[rs1] + imm`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreOp {
    /// `mem8[addr] = rs2 & 0xFF`
    Sb,
    /// `mem16[addr] = rs2 & 0xFFFF`
    Sh,
    /// `mem32[addr] = rs2`
    Sw,
}

impl StoreOp {
    /// Returns the mnemonic name of each store operation
    pub fn mnemonic(self) -> &'static str {
        match self {
            StoreOp::Sb => "sb",
            StoreOp::Sh => "sh",
            StoreOp::Sw => "sw",
        }
    }
}

/// Branch Operations conditionally modify the program counter
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchOp {
    /// if `rs1 == rs2`
    Beq,
    /// if `rs1 != rs2`
    Bne,
    /// if `(rs1 as i32) < (rs2 as i32)`. Signed.
    Blt,
    /// if `(rs1 as i32) >= (rs2 as i32)`. Signed.
    Bge,
    /// if `rs1 < rs2`. Unsigned.
    Bltu,
    /// if `rs1 >= rs2`. Unsigned.
    Bgeu,
}

impl BranchOp {
    /// Returns the mnemonic name of each branch operation
    pub fn mnemonic(self) -> &'static str {
        match self {
            BranchOp::Beq => "beq",
            BranchOp::Bne => "bne",
            BranchOp::Blt => "blt",
            BranchOp::Bge => "bge",
            BranchOp::Bltu => "bltu",
            BranchOp::Bgeu => "bgeu",
        }
    }
}

/// All base instructions
#[allow(missing_docs)]
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instr {
    /// `rd = rs1 op rs2`.
    AluReg { op: AluOp, rd: Reg, rs1: Reg, rs2: Reg },
    /// `rd = rs1 op imm`.
    AluImm { op: AluOp, rd: Reg, rs1: Reg, imm: i32 },
    /// `rd = mem[rs1 + imm]`.
    Load { op: LoadOp, rd: Reg, rs1: Reg, imm: i32 },
    /// `mem[rs1 + imm] = rs2`.
    Store { op: StoreOp, rs1: Reg, rs2: Reg, imm: i32 },
    /// `if rs1 op rs2 { pc = pc + imm }`.
    Branch { op: BranchOp, rs1: Reg, rs2: Reg, imm: i32 },
    /// `rd = imm`.
    Lui { rd: Reg, imm: i32 },
    /// `rd = pc + imm`.
    Auipc { rd: Reg, imm: i32 },
    /// `rd = pc + 4; pc = pc + imm`.
    Jal { rd: Reg, imm: i32 },
    /// `rd = pc + 4; pc = (rs1 + imm) & !1`.
    Jalr { rd: Reg, rs1: Reg, imm: i32 },
    /// Memory ordering fence.
    Fence,
    /// Environment call.
    Ecall,
    /// Breakpoint.
    Ebreak,
}

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instr::AluReg { op, rd, rs1, rs2 } => {
                write!(f, "{} {rd}, {rs1}, {rs2}", op.mnemonic())
            }
            Instr::AluImm { op, rd, rs1, imm } => {
                write!(f, "{} {rd}, {rs1}, {imm}", op.mnemonic_imm())
            }
            Instr::Load { op, rd, rs1, imm } => {
                write!(f, "{} {rd}, {imm}({rs1})", op.mnemonic())
            }
            Instr::Store { op, rs1, rs2, imm } => {
                write!(f, "{} {rs2}, {imm}({rs1})", op.mnemonic())
            }
            Instr::Branch { op, rs1, rs2, imm } => {
                write!(f, "{} {rs1}, {rs2}, {imm}", op.mnemonic())
            }
            Instr::Lui { rd, imm } => {
                let val = *imm as u32 >> 12;
                write!(f, "lui {rd}, {val:#x}")
            }
            Instr::Auipc { rd, imm } => {
                let val = *imm as u32 >> 12;
                write!(f, "auipc {rd}, {val:#x}")
            }
            Instr::Jal { rd, imm } => {
                write!(f, "jal {rd}, {imm}")
            }
            Instr::Jalr { rd, rs1, imm } => {
                write!(f, "jalr {rd}, {imm}({rs1})")
            }
            Instr::Fence => write!(f, "fence"),
            Instr::Ecall => write!(f, "ecall"),
            Instr::Ebreak => write!(f, "ebreak"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instr_is_small() {
        assert!(std::mem::size_of::<Instr>() <= 16);
    }
}

#[cfg(test)]
mod display_tests {
    use super::*;
    use crate::decode::decode;
    use crate::reg::test_reg;

    #[test]
    fn alu_ops_have_the_right_mnemonics() {
        let cases = [
            (AluOp::Add, "add", "addi"),
            (AluOp::Sll, "sll", "slli"),
            (AluOp::Slt, "slt", "slti"),
            (AluOp::Sltu, "sltu", "sltiu"), // not "sltui"
            (AluOp::Xor, "xor", "xori"),
            (AluOp::Srl, "srl", "srli"),
            (AluOp::Sra, "sra", "srai"),
            (AluOp::Or, "or", "ori"),
            (AluOp::And, "and", "andi"),
        ];
        for (op, reg_form, imm_form) in cases {
            assert_eq!(op.mnemonic(), reg_form, "{op:?}");
            assert_eq!(op.mnemonic_imm(), imm_form, "{op:?}");
        }
        assert_eq!(AluOp::Sub.mnemonic(), "sub");
    }

    #[test]
    fn memory_and_branch_ops_have_the_right_mnemonics() {
        let loads = [
            (LoadOp::Lb, "lb"),
            (LoadOp::Lh, "lh"),
            (LoadOp::Lw, "lw"),
            (LoadOp::Lbu, "lbu"),
            (LoadOp::Lhu, "lhu"),
        ];
        for (op, expected) in loads {
            assert_eq!(op.mnemonic(), expected, "{op:?}");
        }
        let stores = [
            (StoreOp::Sb, "sb"),
            (StoreOp::Sh, "sh"),
            (StoreOp::Sw, "sw"),
        ];
        for (op, expected) in stores {
            assert_eq!(op.mnemonic(), expected, "{op:?}");
        }
        let branches = [
            (BranchOp::Beq, "beq"),
            (BranchOp::Bne, "bne"),
            (BranchOp::Blt, "blt"),
            (BranchOp::Bge, "bge"),
            (BranchOp::Bltu, "bltu"),
            (BranchOp::Bgeu, "bgeu"),
        ];
        for (op, expected) in branches {
            assert_eq!(op.mnemonic(), expected, "{op:?}");
        }
    }

    #[test]
    fn alu_reg_displays_as_op_rd_rs1_rs2() {
        let instr = Instr::AluReg {
            op: AluOp::Add,
            rd: test_reg(1),
            rs1: test_reg(2),
            rs2: test_reg(3),
        };
        assert_eq!(instr.to_string(), "add ra, sp, gp");
        let instr = Instr::AluReg {
            op: AluOp::Sub,
            rd: test_reg(5),
            rs1: test_reg(6),
            rs2: test_reg(7),
        };
        assert_eq!(instr.to_string(), "sub t0, t1, t2");
    }

    #[test]
    fn alu_imm_displays_with_the_immediate_mnemonic() {
        let cases = [
            (AluOp::Add, -5, "addi ra, sp, -5"),
            (AluOp::Slt, -5, "slti ra, sp, -5"),
            (AluOp::Sltu, -1, "sltiu ra, sp, -1"),
            (AluOp::Xor, 255, "xori ra, sp, 255"),
            (AluOp::Or, 7, "ori ra, sp, 7"),
            (AluOp::And, 2047, "andi ra, sp, 2047"),
            (AluOp::Sll, 3, "slli ra, sp, 3"),
            (AluOp::Srl, 31, "srli ra, sp, 31"),
            (AluOp::Sra, 3, "srai ra, sp, 3"),
        ];
        for (op, imm, expected) in cases {
            let instr = Instr::AluImm { op, rd: test_reg(1), rs1: test_reg(2), imm };
            assert_eq!(instr.to_string(), expected);
        }
    }

    #[test]
    fn load_displays_as_op_rd_offset_base() {
        let cases = [
            (LoadOp::Lw, -4, "lw a0, -4(sp)"),
            (LoadOp::Lb, 0, "lb a0, 0(sp)"),
            (LoadOp::Lhu, 2047, "lhu a0, 2047(sp)"),
        ];
        for (op, imm, expected) in cases {
            let instr = Instr::Load { op, rd: test_reg(10), rs1: test_reg(2), imm };
            assert_eq!(instr.to_string(), expected);
        }
    }

    #[test]
    fn store_displays_with_the_value_register_first() {
        let cases = [
            (StoreOp::Sw, 4, "sw ra, 4(sp)"),
            (StoreOp::Sb, -4, "sb ra, -4(sp)"),
            (StoreOp::Sh, 0, "sh ra, 0(sp)"),
        ];
        for (op, imm, expected) in cases {
            // value = ra (rs2), base = sp (rs1)
            let instr = Instr::Store { op, rs1: test_reg(2), rs2: test_reg(1), imm };
            assert_eq!(instr.to_string(), expected);
        }
    }

    #[test]
    fn branch_displays_the_offset_in_signed_decimal() {
        let cases = [
            (BranchOp::Beq, -8, "beq ra, sp, -8"),
            (BranchOp::Bne, 8, "bne ra, sp, 8"),
            (BranchOp::Bltu, 4094, "bltu ra, sp, 4094"),
            (BranchOp::Bgeu, -4096, "bgeu ra, sp, -4096"),
        ];
        for (op, imm, expected) in cases {
            let instr = Instr::Branch { op, rs1: test_reg(1), rs2: test_reg(2), imm };
            assert_eq!(instr.to_string(), expected);
        }
    }

    #[test]
    fn lui_and_auipc_display_the_top_twenty_bits_in_hex() {
        let cases = [
            (0x0000_1000_u32, "0x1"),
            (0x0000_0000, "0x0"),
            (0x7FFF_F000, "0x7ffff"),
            (0x8000_0000, "0x80000"),
            (0xFFFF_F000, "0xfffff"),
        ];
        for (imm, operand) in cases {
            let imm = imm as i32;
            assert_eq!(
                Instr::Lui { rd: test_reg(1), imm }.to_string(),
                format!("lui ra, {operand}")
            );
            assert_eq!(
                Instr::Auipc { rd: test_reg(1), imm }.to_string(),
                format!("auipc ra, {operand}")
            );
        }
    }

    #[test]
    fn jumps_display_as_assembly() {
        let jal = Instr::Jal { rd: test_reg(1), imm: 16 };
        assert_eq!(jal.to_string(), "jal ra, 16");
        let jal = Instr::Jal { rd: test_reg(0), imm: -1_048_576 };
        assert_eq!(jal.to_string(), "jal zero, -1048576");
        let jalr = Instr::Jalr { rd: test_reg(1), rs1: test_reg(2), imm: 4 };
        assert_eq!(jalr.to_string(), "jalr ra, 4(sp)");
        let jalr = Instr::Jalr { rd: test_reg(0), rs1: test_reg(1), imm: -4 };
        assert_eq!(jalr.to_string(), "jalr zero, -4(ra)");
    }

    #[test]
    fn instructions_without_operands_display_as_their_name() {
        assert_eq!(Instr::Fence.to_string(), "fence");
        assert_eq!(Instr::Ecall.to_string(), "ecall");
        assert_eq!(Instr::Ebreak.to_string(), "ebreak");
    }

    #[test]
    fn decoded_words_display_correctly() {
        let cases = [
            (0x407302B3, "sub t0, t1, t2"),
            (0x80010093, "addi ra, sp, -2048"),
            (0xFFF13093, "sltiu ra, sp, -1"),
            (0x40315093, "srai ra, sp, 3"),
            (0x8005A503, "lw a0, -2048(a1)"),
            (0x00110223, "sb ra, 4(sp)"),
            (0xFE112E23, "sw ra, -4(sp)"),
            (0xFE208CE3, "beq ra, sp, -8"),
            (0x010000EF, "jal ra, 16"),
            (0x8000006F, "jal zero, -1048576"),
            (0x004100E7, "jalr ra, 4(sp)"),
            (0x000010B7, "lui ra, 0x1"),
            (0xFFFFF0B7, "lui ra, 0xfffff"),
            (0x00001097, "auipc ra, 0x1"),
            (0x0FF0000F, "fence"),
            (0x00000073, "ecall"),
            (0x00100073, "ebreak"),
        ];
        for (word, expected) in cases {
            let instr =
                decode(word).unwrap_or_else(|e| panic!("{word:#010x} failed to decode: {e:?}"));
            assert_eq!(instr.to_string(), expected, "word {word:#010x}");
        }
    }
}
