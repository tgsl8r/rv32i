#!/bin/sh
# Rebuild all.bin from all.s. all.txt should be ground truth written by hand
# Requires llvm
# GNU alternative:
# riscv64-linux-gnu-as -march=rv32i -mabi=ilp32 -o all.o all.s
# riscv64-linux-gnu-objcopy -O binary -j .text all.o all.bin
# riscv64-linux-gnu-objdump -d -M no-aliases all.o
set -eu
cd "$(dirname "$0")"
llvm-mc -triple=riscv32 -filetype=obj -o all.o all.s
llvm-objcopy -O binary --only-section=.text all.o all.bin
llvm-objdump -d -M no-aliases all.o
rm all.o
