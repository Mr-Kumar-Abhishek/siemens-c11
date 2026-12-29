#![cfg_attr(not(test), no_std)]

pub mod c11fs;
pub mod cap;
pub mod ipc;
pub mod irq;
pub mod mem;
pub mod task;
pub mod timer;

pub use c11fs::{C11Fs, CasingColor, MAX_CONTACTS, MAX_DIALED, MAX_LANGUAGES, MAX_MISSED, MAX_RECEIVED, MAX_SMS};
pub use cap::{CapError, CapSet};
pub use ipc::{IpcEndpoint, IpcError, Message};
pub use irq::{IrqError, IrqRing, IrqSource};
pub use mem::{MemError, SramBudget, FLASH_LIMIT, SRAM_LIMIT};
pub use task::{SchedError, Scheduler, TaskControlBlock, TaskState};
pub use timer::SysTimer;
