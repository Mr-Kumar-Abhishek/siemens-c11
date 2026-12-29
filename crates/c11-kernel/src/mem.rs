pub const FLASH_LIMIT: usize = 524_288;
pub const SRAM_LIMIT: usize = 65_536;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemError {
    OutOfSram,
}

/// Static 64 KB SRAM budget allocator for Siemens C11 micro-kernel & servers.
pub struct SramBudget {
    pub limit: usize,
    pub used: usize,
}

impl Default for SramBudget {
    fn default() -> Self {
        Self::new()
    }
}

impl SramBudget {
    pub const fn new() -> Self {
        Self { limit: SRAM_LIMIT, used: 0 }
    }

    pub fn alloc(&mut self, bytes: usize) -> Result<usize, MemError> {
        let next = self.used.saturating_add(bytes);
        if next > self.limit {
            return Err(MemError::OutOfSram);
        }
        let offset = self.used;
        self.used = next;
        Ok(offset)
    }

    pub const fn remaining(&self) -> usize {
        self.limit.saturating_sub(self.used)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::c11fs::C11Fs;

    #[test]
    fn sram_budget_enforces_64k_limit() {
        let mut sram = SramBudget::new();
        let fs_size = core::mem::size_of::<C11Fs>();
        assert!(sram.alloc(fs_size).is_ok());
        assert_eq!(sram.alloc(SRAM_LIMIT), Err(MemError::OutOfSram));
    }
}
