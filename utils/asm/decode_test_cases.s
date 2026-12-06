# R-type
add  x1, x2, x3
sub  x5, x6, x7
sll  x10, x11, x12
slt  x13, x14, x15
sltu x16, x17, x18
xor  x19, x20, x21
srl  x22, x23, x24
sra  x25, x26, x27
or   x28, x29, x30
and  x31, x1, x2

# Edge cases
add  x0, x0, x0
and  x31, x31, x31
sub  x31, x0, x1

# M extension
mul  x10, x10, x11

# Other formats
addi x1, x2, -2048
sw   x1, -4(x2)
beq  x1, x2, .+8

# No operands
ecall
ebreak
