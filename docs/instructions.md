# RV32I instruction set reference

[Unprivileged architecture RISC-V instruction manual](https://riscv.github.io/riscv-isa-manual/snapshot/spec/#vol:unpriv)
Find the RV32I Base Integer Instruction Set spec in chapter 2.1

## Instruction Formats

### R-type
```
 31          25 24     20 19     15 14    12 11           7 6        0 
+--------------+---------+---------+--------+--------------+----------+
|    funct7    |   rs2   |   rs1   | funct3 |      rd      |  opcode  |
+--------------+---------+---------+--------+--------------+----------+
```

### I-type
```
 31                    20 19     15 14    12 11           7 6        0 
+------------------------+---------+--------+--------------+----------+
|       imm[11:0]        |   rs1   | funct3 |      rd      |  opcode  |
+------------------------+---------+--------+--------------+----------+
```

### S-type
```
 31          25 24     20 19     15 14    12 11           7 6        0 
+--------------+---------+---------+--------+--------------+----------+
|  imm[11:5]   |   rs2   |   rs1   | funct3 |   imm[4:0]   |  opcode  |
+--------------+---------+---------+--------+--------------+----------+
```

### B-type
```
 31          25 24     20 19     15 14    12 11           7 6        0 
+--------------+---------+---------+--------+--------------+----------+
| imm[12|10:5] |   rs2   |   rs1   | funct3 | imm[4:1|11]  |  opcode  |
+--------------+---------+---------+--------+--------------+----------+
```

### U-type
```
 31                                       12 11           7 6        0 
+-------------------------------------------+--------------+----------+
|                 imm[31:12]                |      rd      |  opcode  |
+-------------------------------------------+--------------+----------+
```

### J-type
```
 31                                       12 11           7 6        0 
+-------------------------------------------+--------------+----------+
|           imm[20|10:1|11|19:12]           |      rd      |  opcode  |
+-------------------------------------------+--------------+----------+
```


### Instuctions for each format

| Format | Used by |
| --- | --- |
| R | register-register arithmetic and logic (`add`, `sub`, `sll`, `slt`, `sltu`, `xor`, `srl`, `sra`, `or`, `and`) |
| I | immediate arithmetic and logic, loads, `jalr`, `fence`, `ecall`, `ebreak` |
| S | stores |
| B | conditional branches |
| U | `lui`, `auipc` |
| J | `jal` |

## The Opcodes


| Name | Syntax | Fmt | Opcode name | Opcode [6:0] | funct3 [14:12] | funct7 [31:25] / imm[11:0] |
| --- | --- | --- | --- | --- | --- | --- |
| `lui` | `lui rd, imm` | U | LUI | `0110111` (0x37) | - | - |
| `auipc` | `auipc rd, imm` | U | AUIPC | `0010111` (0x17) | - | - |
| `jal` | `jal rd, offset` | J | JAL | `1101111` (0x6F) | - | - |
| `jalr` | `jalr rd, offset(rs1)` | I | JALR | `1100111` (0x67) | `000` | - |
| `beq` | `beq rs1, rs2, offset` | B | BRANCH | `1100011` (0x63) | `000` | - |
| `bne` | `bne rs1, rs2, offset` | B | BRANCH | `1100011` (0x63) | `001` | - |
| `blt` | `blt rs1, rs2, offset` | B | BRANCH | `1100011` (0x63) | `100` | - |
| `bge` | `bge rs1, rs2, offset` | B | BRANCH | `1100011` (0x63) | `101` | - |
| `bltu` | `bltu rs1, rs2, offset` | B | BRANCH | `1100011` (0x63) | `110` | - |
| `bgeu` | `bgeu rs1, rs2, offset` | B | BRANCH | `1100011` (0x63) | `111` | - |
| `lb` | `lb rd, offset(rs1)` | I | LOAD | `0000011` (0x03) | `000` | - |
| `lh` | `lh rd, offset(rs1)` | I | LOAD | `0000011` (0x03) | `001` | - |
| `lw` | `lw rd, offset(rs1)` | I | LOAD | `0000011` (0x03) | `010` | - |
| `lbu` | `lbu rd, offset(rs1)` | I | LOAD | `0000011` (0x03) | `100` | - |
| `lhu` | `lhu rd, offset(rs1)` | I | LOAD | `0000011` (0x03) | `101` | - |
| `sb` | `sb rs2, offset(rs1)` | S | STORE | `0100011` (0x23) | `000` | - |
| `sh` | `sh rs2, offset(rs1)` | S | STORE | `0100011` (0x23) | `001` | - |
| `sw` | `sw rs2, offset(rs1)` | S | STORE | `0100011` (0x23) | `010` | - |
| `addi` | `addi rd, rs1, imm` | I | OP-IMM | `0010011` (0x13) | `000` | - |
| `slti` | `slti rd, rs1, imm` | I | OP-IMM | `0010011` (0x13) | `010` | - |
| `sltiu` | `sltiu rd, rs1, imm` | I | OP-IMM | `0010011` (0x13) | `011` | - |
| `xori` | `xori rd, rs1, imm` | I | OP-IMM | `0010011` (0x13) | `100` | - |
| `ori` | `ori rd, rs1, imm` | I | OP-IMM | `0010011` (0x13) | `110` | - |
| `andi` | `andi rd, rs1, imm` | I | OP-IMM | `0010011` (0x13) | `111` | - |
| `slli` | `slli rd, rs1, shamt` | I | OP-IMM | `0010011` (0x13) | `001` | `0000000` |
| `srli` | `srli rd, rs1, shamt` | I | OP-IMM | `0010011` (0x13) | `101` | `0000000` |
| `srai` | `srai rd, rs1, shamt` | I | OP-IMM | `0010011` (0x13) | `101` | `0100000` |
| `add` | `add rd, rs1, rs2` | R | OP | `0110011` (0x33) | `000` | `0000000` |
| `sub` | `sub rd, rs1, rs2` | R | OP | `0110011` (0x33) | `000` | `0100000` |
| `sll` | `sll rd, rs1, rs2` | R | OP | `0110011` (0x33) | `001` | `0000000` |
| `slt` | `slt rd, rs1, rs2` | R | OP | `0110011` (0x33) | `010` | `0000000` |
| `sltu` | `sltu rd, rs1, rs2` | R | OP | `0110011` (0x33) | `011` | `0000000` |
| `xor` | `xor rd, rs1, rs2` | R | OP | `0110011` (0x33) | `100` | `0000000` |
| `srl` | `srl rd, rs1, rs2` | R | OP | `0110011` (0x33) | `101` | `0000000` |
| `sra` | `sra rd, rs1, rs2` | R | OP | `0110011` (0x33) | `101` | `0100000` |
| `or` | `or rd, rs1, rs2` | R | OP | `0110011` (0x33) | `110` | `0000000` |
| `and` | `and rd, rs1, rs2` | R | OP | `0110011` (0x33) | `111` | `0000000` |
| `fence` | `fence pred, succ` | I | MISC-MEM | `0001111` (0x0F) | `000` | - |
| `ecall` | `ecall` | I | SYSTEM | `1110011` (0x73) | `000` | `000000000000` |
| `ebreak` | `ebreak` | I | SYSTEM | `1110011` (0x73) | `000` | `000000000001` |


Weird things:

- `slli`, `srli` and `srai` are I-type but the low five bits of the immediate field hold the shift amount (`shamt`) and the top seven bits select the operation (this lines up with `funct7`).
- `ecall` and `ebreak` have every field fixed. They differ only in `imm[11:0]`, which is why that value appears in the last column.
- `fence` uses the I-type layout with `funct3 = 000`. Its immediate field holds the ordering bits but I think we can ignore that for a single hart sim.
- `jalr`, the loads and the immediate arithmetic instructions all share the I-type layout and are identified by opcode.
