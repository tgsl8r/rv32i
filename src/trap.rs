//! Trap is an error type in the architecture which represents a guest-caused
//! reason why a `Cpu::step` instruction did not retire. This is always a
//! problem with the program or intentionally casued by the program in the case
//! of ebreak and ecall instructions.

use crate::bus::BusError;

/// A RISC-V synchronous exception, named as in the privileged specification.
/// [The mcause Register](https://docs.riscv.org/reference/isa/v20260120/priv/machine.html#mcause)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trap {
    /// A jump or taken branch to an address that is not a multiple of 4. Cause
    /// 0.
    InstructionAddressMisaligned {
        /// The bad target, or the bad `pc`.
        addr: u32,
    },
    /// The instruction could not be fetched. Cause 1.
    InstructionAccessFault {
        /// The address of the fetch.
        addr: u32,
    },
    /// The word is not an instruction this CPU implements. Cause 2.
    IllegalInstruction {
        /// The raw instruction word.
        word: u32,
    },
    /// `ebreak`. Cause 3.
    Breakpoint,
    /// A load from a misaligned address. Cause 4.
    LoadAddressMisaligned {
        /// The load address.
        addr: u32,
    },
    /// A load that could not be performed. Cause 5.
    LoadAccessFault {
        /// The load address.
        addr: u32,
    },
    /// A store to a misaligned address. Cause 6.
    StoreAddressMisaligned {
        /// The store address.
        addr: u32,
    },
    /// A store that could not be performed. Cause 7.
    StoreAccessFault {
        /// The store address.
        addr: u32,
    },
    /// `ecall`. Cause 11 when it is executed in machine mode.
    EnvironmentCall,
}

/// Which kind of memory access failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// An instruction fetch.
    Fetch,
    /// A load.
    Load,
    /// A store.
    Store,
}

/// Why `step` returned without retiring an instruction. Either a Trap (guest
/// caused) or HostIo (an error in the simulator)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepError {
    /// The program did something the architecture says traps.
    Trap(Trap),
    /// The host failed underneath the program, for example a closed pipe.
    HostIo {
        /// The address of the access.
        addr: u32,
        /// What kind of host error it was.
        kind: io::ErrorKind,
    },
}

impl From<Trap> for StepError {
    fn from(trap: Trap) -> StepError {
        StepError::Trap(trap)
    }
}

impl StepError {
    /// Classifies a bus error by the kind of access that produced it.
    #[must_use]
    pub fn from_bus(error: BusError, access: Access) -> StepError {
        match error {
            BusError::Misaligned { addr, width: _ } => match access {
                Access::Fetch => StepError::Trap(Trap::InstructionAddressMisaligned { addr }),
                Access::Load => StepError::Trap(Trap::LoadAddressMisaligned { addr }),
                Access::Store => StepError::Trap(Trap::StoreAddressMisaligned { addr }),
            },
            BusError::AccessFault { addr, width: _ } => match access {
                Access::Fetch => StepError::Trap(Trap::InstructionAccessFault { addr }),
                Access::Load => StepError::Trap(Trap::LoadAccessFault { addr }),
                Access::Store => StepError::Trap(Trap::StoreAccessFault { addr }),
            },
            BusError::HostIo { addr, kind } => StepError::HostIo { addr, kind },
        }
    }
}

impl std::error::Error for Trap {}
impl std::error::Error for StepError {}
