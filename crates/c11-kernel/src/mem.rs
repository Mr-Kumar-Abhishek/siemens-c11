/// Siemens C11 static memory budget: 512 KB NOR flash, 64 KB SRAM.
pub const FLASH_LIMIT: usize = 524_288;
pub const SRAM_LIMIT: usize = 65_536;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryBudget {
    pub flash_limit: usize,
    pub sram_limit: usize,
    pub kernel_sram_bytes: usize,
}

impl MemoryBudget {
    pub const fn new(kernel_sram_bytes: usize) -> Self {
        Self {
            flash_limit: FLASH_LIMIT,
            sram_limit: SRAM_LIMIT,
            kernel_sram_bytes,
        }
    }

    pub const fn within_sram_budget(&self) -> bool {
        self.kernel_sram_bytes <= self.sram_limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::c11fs::C11Fs;

    #[test]
    fn c11fs_fits_within_64k_sram() {
        let sz = core::mem::size_of::<C11Fs>();
        let budget = MemoryBudget::new(sz);
        assert!(budget.within_sram_budget(), "C11Fs size {sz} exceeds 64 KB SRAM");
    }
}
