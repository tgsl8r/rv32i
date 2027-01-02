//! The CPU is a struct containing an array of registers, a program counter and
//! a memory bus.

use crate::bus::Bus;
use crate::reg::Reg;

/// A single RV32I hart.
#[derive(Debug)]
pub struct Cpu<B: Bus> {
    regs: [u32; Reg::COUNT],
    pc: u32,
    bus: B,
}

impl<B: Bus> Cpu<B> {
    /// Creates a CPU with all registers zero
    #[must_use]
    pub fn new(bus: B, pc: u32) -> Cpu<B> {
        let regs = [0u32; Reg::COUNT];
        Cpu { regs, bus, pc }
    }

    /// The address of the next instruction
    #[must_use]
    pub fn pc(&self) -> u32 {
        self.pc
    }

    /// Sets the program counter
    pub fn set_pc(&mut self, pc: u32) {
        self.pc = pc;
    }

    /// Reads a register. `x0` always reads as zero
    #[must_use]
    pub fn reg(&self, r: Reg) -> u32 {
        match r.index() {
            0 => 0,
            _ => self.regs[r.index()],
        }
    }

    /// Writes a register. A write to `x0` is ignored
    pub fn set_reg(&mut self, r: Reg, value: u32) {
        match r.index() {
            0 => (),
            _ => self.regs[r.index()] = value,
        }
    }

    /// The bus, for inspection.
    #[must_use]
    pub fn bus(&self) -> &B {
        &self.bus
    }

    /// The bus, for changing.
    pub fn bus_mut(&mut self) -> &mut B {
        &mut self.bus
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system_bus::{RAM_BASE, SystemBus};

    fn cpu() -> Cpu<SystemBus<Vec<u8>>> {
        Cpu::new(SystemBus::new(Vec::new()), RAM_BASE)
    }

    fn x(n: u8) -> Reg {
        Reg::new(n).expect("register number in range")
    }

    #[test]
    fn a_new_cpu_has_zeroed_registers_and_the_requested_pc() {
        let cpu = cpu();
        assert_eq!(cpu.pc(), RAM_BASE);
        for n in 0..32 {
            assert_eq!(cpu.reg(x(n)), 0, "x{n}");
        }
    }
}
