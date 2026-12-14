# U-type
lui   x1, 0
lui   x2, 1
lui   x3, 0x7ffff
lui   x4, 0x80000
lui   x5, 0xfffff
auipc x6, 0
auipc x7, 1
auipc x8, 0xfffff

# Jumps
jal   x1, .+16
jal   x31, .+1048574
jal   x0, .-1048576
jal   x5, .-4
jalr  x1, 4(x2)
jalr  x5, 2047(x6)
jalr  x7, -2048(x8)
jalr  x0, 0(x1)

# Branches
beq   x1, x2, .+8
bne   x3, x4, .-8
blt   x5, x6, .+4094
bge   x7, x8, .-4096
bltu  x9, x10, .+4
bgeu  x31, x0, .-4

# Loads
lb    x1, 0(x2)
lh    x3, -2048(x4)
lw    x5, 2047(x6)
lbu   x7, -1(x8)
lhu   x9, 4(x10)
lw    x31, -4(x31)

# Stores
sb    x1, 0(x2)
sh    x3, -2048(x4)
sw    x5, 2047(x6)
sw    x31, -4(x30)

# Reg-imm ALU
addi  x1, x2, -2048
addi  x3, x4, 2047
addi  x0, x0, 0
slti  x5, x6, -1
sltiu x7, x8, -1
sltiu x9, x10, 2047
xori  x11, x12, -1
ori   x13, x14, 255
andi  x15, x16, 2047
slli  x17, x18, 0
slli  x19, x20, 31
srli  x21, x22, 1
srli  x23, x24, 31
srai  x25, x26, 3
srai  x27, x28, 31

# Reg-reg ALU
add   x1, x2, x3
sub   x5, x6, x7
sll   x10, x11, x12
slt   x13, x14, x15
sltu  x16, x17, x18
xor   x19, x20, x21
srl   x22, x23, x24
sra   x25, x26, x27
or    x28, x29, x30
and   x31, x1, x2

# System / Mem
fence
ecall
ebreak
