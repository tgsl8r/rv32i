//! The instruction decoder

use crate::bits::{field, sext};
use crate::instr::{AluOp, BranchOp, Instr, LoadOp, StoreOp};
use crate::reg::Reg;
use std::fmt;

// -----
// All opcodes
// -----

const LUI: u32 = 0b011_0111;
const AUIPC: u32 = 0b001_0111;
const JAL: u32 = 0b110_1111;
const JALR: u32 = 0b110_0111;
const BRANCH: u32 = 0b110_0011;
const LOAD: u32 = 0b000_0011;
const STORE: u32 = 0b010_0011;
const OP_IMM: u32 = 0b001_0011;
const OP: u32 = 0b011_0011;
const MEM: u32 = 0b000_1111;
const SYS: u32 = 0b111_0011;

/// Public interface to the decoder, accepts a single 32 bit word, returns the
/// instuction object with the extracted fields or a DecodeError.
pub fn decode(word: u32) -> Result<Instr, DecodeError> {
    // Zero is explicitly reserved as illegal in the spec to catch attempts to
    // execute empty memory
    if word == 0 {
        return Err(DecodeError::Illegal(word));
    }
    // 16-bit instructions unsupported
    if field(word, 1, 0) != 0b11 {
        return Err(DecodeError::Unsupported(word));
    }
    match opcode(word) {
        LUI => Ok(Instr::Lui { rd: rd(word), imm: imm_u(word) }),
        AUIPC => Ok(Instr::Auipc { rd: rd(word), imm: imm_u(word) }),
        JAL => Ok(Instr::Jal { rd: rd(word), imm: imm_j(word) }),
        JALR if funct3(word) != 0x001 => {
            Ok(Instr::Jalr { rd: rd(word), rs1: rs1(word), imm: imm_i(word) })
        }
        JALR => Err(DecodeError::Illegal(word)),
        BRANCH => decode_branch(word),
        LOAD => decode_load(word),
        STORE => decode_store(word),
        OP_IMM => decode_op_imm(word),
        OP => decode_op(word),
        MEM => Ok(Instr::Fence),
        SYS => decode_sys(word),
        _ => Err(DecodeError::Illegal(word)),
    }
}

// -----
// Grouped op decodes
// TODO: Correctly return unsupported instead of illegal where appropriate
// -----

fn decode_branch(word: u32) -> Result<Instr, DecodeError> {
    let op = match funct3(word) {
        0b000 => BranchOp::Beq,
        0b001 => BranchOp::Bne,
        0b100 => BranchOp::Blt,
        0b101 => BranchOp::Bge,
        0b110 => BranchOp::Bltu,
        0b111 => BranchOp::Bgeu,
        _ => return Err(DecodeError::Illegal(word)),
    };
    Ok(Instr::Branch { op, rs1: rs1(word), rs2: rs2(word), imm: imm_b(word) })
}

fn decode_load(word: u32) -> Result<Instr, DecodeError> {
    let op = match funct3(word) {
        0b000 => LoadOp::Lb,
        0b001 => LoadOp::Lh,
        0b010 => LoadOp::Lw,
        0b100 => LoadOp::Lbu,
        0b101 => LoadOp::Lhu,
        _ => return Err(DecodeError::Illegal(word)),
    };
    Ok(Instr::Load { op, rd: rd(word), rs1: rs1(word), imm: imm_i(word) })
}

fn decode_store(word: u32) -> Result<Instr, DecodeError> {
    let op = match funct3(word) {
        0b000 => StoreOp::Sb,
        0b001 => StoreOp::Sh,
        0b010 => StoreOp::Sw,
        _ => return Err(DecodeError::Illegal(word)),
    };
    Ok(Instr::Store { op, rs1: rs1(word), rs2: rs2(word), imm: imm_s(word) })
}

fn decode_op_imm(word: u32) -> Result<Instr, DecodeError> {
    let (op, imm) = match funct3(word) {
        0b000 => (AluOp::Add, imm_i(word)),
        0b010 => (AluOp::Slt, imm_i(word)),
        0b011 => (AluOp::Sltu, imm_i(word)),
        0b100 => (AluOp::Xor, imm_i(word)),
        0b110 => (AluOp::Or, imm_i(word)),
        0b111 => (AluOp::And, imm_i(word)),
        0b001 | 0b101 => {
            let shamt = field(word, 24, 20) as i32;
            match (funct3(word), funct7(word)) {
                (0b001, 0b000_0000) => (AluOp::Sll, shamt),
                (0b101, 0b000_0000) => (AluOp::Srl, shamt),
                (0b101, 0b010_0000) => (AluOp::Sra, shamt),
                _ => return Err(DecodeError::Illegal(word)),
            }
        }
        _ => unreachable!("funct3 is a 3-bit field and all eight values are handled"),
    };
    Ok(Instr::AluImm { op, rd: rd(word), rs1: rs1(word), imm })
}

fn decode_op(word: u32) -> Result<Instr, DecodeError> {
    let op = match funct3(word) {
        0b000 => match funct7(word) {
            0b000_0000 => AluOp::Add,
            0b010_0000 => AluOp::Sub,
            0b000_0001 => return Err(DecodeError::Unsupported(word)), // mul
            _ => return Err(DecodeError::Illegal(word)),
        },
        0b001 => AluOp::Sll,
        0b010 => AluOp::Slt,
        0b011 => AluOp::Sltu,
        0b100 => AluOp::Xor,
        0b101 => match funct7(word) {
            0b000_0000 => AluOp::Srl,
            0b010_0000 => AluOp::Sra,
            _ => return Err(DecodeError::Illegal(word)),
        },
        0b110 => AluOp::Or,
        0b111 => AluOp::And,
        _ => unreachable!("funct3 is a 3-bit field and all eight values are handled"),
    };
    Ok(Instr::AluReg { op, rd: rd(word), rs1: rs1(word), rs2: rs2(word) })
}

fn decode_sys(word: u32) -> Result<Instr, DecodeError> {
    match word {
        0x0000_0073 => Ok(Instr::Ecall),
        0x0010_0073 => Ok(Instr::Ebreak),
        0x3020_0073 | 0x1050_0073 => Err(DecodeError::Unsupported(word)), // mret and wfi
        _ if funct3(word) != 0 => Err(DecodeError::Unsupported(word)),    // CSR instructions
        _ => Err(DecodeError::Illegal(word)),
    }
}

// -----
// Fields which are in the same location in all instruction format are extracted
// as unsigned 32 bit integers or as register references.
// -----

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

// -----
// Immediates are extracted from instructions and returned as signed 32 bit
// integers.
// -----

/// Extracts the immediate from an I-type instruction
fn imm_i(word: u32) -> i32 {
    sext(field(word, 31, 20), 12) as i32
}

/// Extracts the immediate form an S-type instruction
fn imm_s(word: u32) -> i32 {
    let high = field(word, 31, 25); // imm[11:5]
    let low = field(word, 11, 7); // imm[4:0]
    let imm = (high << 5) | low;
    sext(imm, 12) as i32
}

/// Extracts the immediate from an B-type instruction
fn imm_b(word: u32) -> i32 {
    // TODO: Do this better, maybe with masks?
    let highest = field(word, 31, 31) << 12;
    let high = field(word, 7, 7) << 11;
    let mid = field(word, 30, 25) << 5;
    let low = field(word, 11, 8) << 1;
    let imm = highest | high | mid | low;
    sext(imm, 13) as i32
}

/// Extracts the immediate from an U-type instruction
fn imm_u(word: u32) -> i32 {
    let imm = field(word, 31, 12);
    (imm << 12) as i32
}

/// Extracts the immediate from an J-type instruction
fn imm_j(word: u32) -> i32 {
    // TODO: Do this better, maybe with masks?
    let highest = field(word, 31, 31) << 20;
    let high = field(word, 19, 12) << 12;
    let mid = field(word, 20, 20) << 11;
    let low = field(word, 30, 21) << 1;
    let imm = highest | high | mid | low;
    sext(imm, 21) as i32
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

        // test cases generated using llvm-mc to assemble instructions (see
        // /utils/asm)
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
            // add x1, x2, x3
            Case {
                word: 0x003100B3,
                opcode: 0x33,
                rd: test_reg(1),
                funct3: 0,
                rs1: test_reg(2),
                rs2: test_reg(3),
                funct7: 0x00,
            },
            // sll x10, x11, x12
            Case {
                word: 0x00C59533,
                opcode: 0x33,
                rd: test_reg(10),
                funct3: 1,
                rs1: test_reg(11),
                rs2: test_reg(12),
                funct7: 0x00,
            },
            // slt x13, x14, x15
            Case {
                word: 0x00F726B3,
                opcode: 0x33,
                rd: test_reg(13),
                funct3: 2,
                rs1: test_reg(14),
                rs2: test_reg(15),
                funct7: 0x00,
            },
            // sltu x16, x17, x18
            Case {
                word: 0x0128B833,
                opcode: 0x33,
                rd: test_reg(16),
                funct3: 3,
                rs1: test_reg(17),
                rs2: test_reg(18),
                funct7: 0x00,
            },
            // xor x19, x20, x21
            Case {
                word: 0x015A49B3,
                opcode: 0x33,
                rd: test_reg(19),
                funct3: 4,
                rs1: test_reg(20),
                rs2: test_reg(21),
                funct7: 0x00,
            },
            // srl x22, x23, x24
            Case {
                word: 0x018BDB33,
                opcode: 0x33,
                rd: test_reg(22),
                funct3: 5,
                rs1: test_reg(23),
                rs2: test_reg(24),
                funct7: 0x00,
            },
            // sra x25, x26, x27
            Case {
                word: 0x41BD5CB3,
                opcode: 0x33,
                rd: test_reg(25),
                funct3: 5,
                rs1: test_reg(26),
                rs2: test_reg(27),
                funct7: 0x20,
            },
            // or x28, x29, x30
            Case {
                word: 0x01EEEE33,
                opcode: 0x33,
                rd: test_reg(28),
                funct3: 6,
                rs1: test_reg(29),
                rs2: test_reg(30),
                funct7: 0x00,
            },
            // and x31, x1, x2
            Case {
                word: 0x0020FFB3,
                opcode: 0x33,
                rd: test_reg(31),
                funct3: 7,
                rs1: test_reg(1),
                rs2: test_reg(2),
                funct7: 0x00,
            },
            // Edge cases
            // add x0, x0, x0
            Case {
                word: 0x00000033,
                opcode: 0x33,
                rd: test_reg(0),
                funct3: 0,
                rs1: test_reg(0),
                rs2: test_reg(0),
                funct7: 0x00,
            },
            // and x31, x31, x31
            Case {
                word: 0x01FFFFB3,
                opcode: 0x33,
                rd: test_reg(31),
                funct3: 7,
                rs1: test_reg(31),
                rs2: test_reg(31),
                funct7: 0x00,
            },
            // sub x31, x0, x1
            Case {
                word: 0x40100FB3,
                opcode: 0x33,
                rd: test_reg(31),
                funct3: 0,
                rs1: test_reg(0),
                rs2: test_reg(1),
                funct7: 0x20,
            },
            // Not base RV32I, but we shouldn't care at this stage
            // mul x10, x10, x11 (M extension: funct7 = 0x01)
            Case {
                word: 0x02B50533,
                opcode: 0x33,
                rd: test_reg(10),
                funct3: 0,
                rs1: test_reg(10),
                rs2: test_reg(11),
                funct7: 0x01,
            },
            // No operands
            // ecall
            Case {
                word: 0x00000073,
                opcode: 0x73,
                rd: test_reg(0),
                funct3: 0,
                rs1: test_reg(0),
                rs2: test_reg(0),
                funct7: 0x00,
            },
            // ebreak
            Case {
                word: 0x00100073,
                opcode: 0x73,
                rd: test_reg(0),
                funct3: 0,
                rs1: test_reg(0),
                rs2: test_reg(1),
                funct7: 0x00,
            },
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

    #[test]
    fn imm_i_known_words() {
        let cases: [(u32, i32); 3] = [
            (0x8001_0093, -2048), // addi x1, x2, -2048
            (0x7FF1_0093, 2047),  // addi x1, x2, 2047
            (0xFFF1_3093, -1),    // sltiu x1, x2, -1
        ];
        for (word, expected) in cases {
            assert_eq!(imm_i(word), expected, "imm_i of {word:#010x}");
        }
    }

    #[test]
    fn imm_s_known_words() {
        let cases: [(u32, i32); 2] = [
            (0x0011_0223, 4),  // sb x1, 4(x2)
            (0xFE11_2E23, -4), // sw x1, -4(x2)
        ];
        for (word, expected) in cases {
            assert_eq!(imm_s(word), expected, "imm_s of {word:#010x}");
        }
    }

    #[test]
    fn imm_b_known_words() {
        let cases: [(u32, i32); 4] = [
            (0x0020_8463, 8),     // beq x1, x2, 8
            (0xFE20_8CE3, -8),    // beq x1, x2, -8
            (0x7E00_0FE3, 4094),  // beq x0, x0, 4094
            (0x8000_0063, -4096), // beq x0, x0, -4096
        ];
        for (word, expected) in cases {
            assert_eq!(imm_b(word), expected, "imm_b of {word:#010x}");
        }
    }

    #[test]
    fn imm_j_known_words() {
        let cases: [(u32, i32); 3] = [
            (0x0100_00EF, 16),         // jal x1, 16
            (0x7FFF_F06F, 1_048_574),  // jal x0, 1048574
            (0x8000_006F, -1_048_576), // jal x0, -1048576
        ];
        for (word, expected) in cases {
            assert_eq!(imm_j(word), expected, "imm_j of {word:#010x}");
        }
    }

    #[test]
    fn imm_u_known_words() {
        let cases: [(u32, i32); 2] = [
            (0x0000_10B7, 4096),  // lui x1, 1
            (0xFFFF_F0B7, -4096), // lui x1, 0xFFFFF
        ];
        for (word, expected) in cases {
            assert_eq!(imm_u(word), expected, "imm_u of {word:#010x}");
        }
    }

    #[test]
    fn decode_known_words() {
        let cases: [(u32, Result<Instr, DecodeError>); 3] = [
            (0xFFFF_FFFF, Err(DecodeError::Illegal(0xFFFF_FFFF))),
            (0x0000_0001, Err(DecodeError::Unsupported(0x0000_0001))),
            (0x000010B7, Ok(Instr::Lui { rd: test_reg(1), imm: 4096 })),
        ];
        for (word, expected) in cases {
            assert_eq!(decode(word), expected, "decoded {word:#010x}");
        }
    }

    #[test]
    fn decode_never_panics() {
        let mut x: u32 = 0x1234_5678;
        for _ in 0..1_000_000 {
            // xorshift32
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            if let Ok(instr) = decode(x) {
                let _ = instr.to_string();
            }
        }
    }

    #[test]
    fn decode_rejects_unsupported_and_illegal_words() {
        struct Case {
            word: u32,
            error: fn(u32) -> DecodeError,
            what: &'static str,
        }

        let cases = [
            // extension or privileged mode
            Case {
                word: 0x02B5_0533,
                error: DecodeError::Unsupported,
                what: "mul a0, a0, a1",
            },
            Case {
                word: 0x3000_1073,
                error: DecodeError::Unsupported,
                what: "csrw mstatus, zero",
            },
            Case {
                word: 0x3020_0073,
                error: DecodeError::Unsupported,
                what: "mret",
            },
            Case {
                word: 0x1050_0073,
                error: DecodeError::Unsupported,
                what: "wfi",
            },
            Case {
                word: 0x0000_0001,
                error: DecodeError::Unsupported,
                what: "16-bit c.nop in the low half",
            },
            // Not valid in any extension we know of, or RV64-only
            Case {
                word: 0x7E00_0033,
                error: DecodeError::Illegal,
                what: "OP with funct7 = 0111111",
            },
            Case {
                word: 0x0200_1013,
                error: DecodeError::Illegal,
                what: "slli x0, x0, 32 (RV64 only)",
            },
            Case {
                word: 0x0000_7003,
                error: DecodeError::Illegal,
                what: "load with funct3 = 111",
            },
            Case {
                word: 0x0001_3083,
                error: DecodeError::Illegal,
                what: "ld ra, 0(sp) (RV64 only)",
            },
            Case {
                word: 0x0000_1067,
                error: DecodeError::Illegal,
                what: "jalr with funct3 = 001",
            },
        ];

        for c in cases {
            assert_eq!(
                decode(c.word),
                Err((c.error)(c.word)),
                "{} ({:#010x})",
                c.what,
                c.word
            );
        }
    }
}
