use c11_arch::mmio::{ReadOnly, WriteOnly};

/// Siemens C11 internal NOR flash: 512 KB (128 × 4 KB sectors), no memory card slot.
pub const FLASH_SIZE: usize = 524_288;
pub const SECTOR_SIZE: usize = 4096;
pub const SECTOR_COUNT: usize = FLASH_SIZE / SECTOR_SIZE;

const FLASH_MMIO_BASE: usize = 0x5000_2000;
const FLASH_CMD_REG: usize = FLASH_MMIO_BASE;
const FLASH_ADDR_REG: usize = FLASH_MMIO_BASE + 0x04;
const FLASH_DATA_REG: usize = FLASH_MMIO_BASE + 0x08;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashError {
    OutOfBounds,
    Unaligned,
}

pub trait NorFlash {
    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError>;
    fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError>;
    fn erase_sector(&mut self, sector: usize) -> Result<(), FlashError>;
}

/// Bare-metal MMIO NOR flash controller.
pub struct NorFlashMmio;

impl NorFlashMmio {
    pub const fn new() -> Self {
        Self
    }
}

impl NorFlash for NorFlashMmio {
    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError> {
        if offset.saturating_add(buf.len()) > FLASH_SIZE {
            return Err(FlashError::OutOfBounds);
        }
        let addr_reg = WriteOnly::<u32>::new(FLASH_ADDR_REG);
        let data_reg = ReadOnly::<u8>::new(FLASH_DATA_REG);
        let mut i = 0;
        while i < buf.len() {
            unsafe {
                addr_reg.write((offset + i) as u32);
                buf[i] = data_reg.read();
            }
            i += 1;
        }
        Ok(())
    }

    fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError> {
        if offset.saturating_add(data.len()) > FLASH_SIZE {
            return Err(FlashError::OutOfBounds);
        }
        let cmd_reg = WriteOnly::<u32>::new(FLASH_CMD_REG);
        let addr_reg = WriteOnly::<u32>::new(FLASH_ADDR_REG);
        let data_reg = WriteOnly::<u8>::new(FLASH_DATA_REG);
        let mut i = 0;
        while i < data.len() {
            unsafe {
                addr_reg.write((offset + i) as u32);
                data_reg.write(data[i]);
                cmd_reg.write(0x02);
            }
            i += 1;
        }
        Ok(())
    }

    fn erase_sector(&mut self, sector: usize) -> Result<(), FlashError> {
        if sector >= SECTOR_COUNT {
            return Err(FlashError::OutOfBounds);
        }
        let cmd_reg = WriteOnly::<u32>::new(FLASH_CMD_REG);
        let addr_reg = WriteOnly::<u32>::new(FLASH_ADDR_REG);
        unsafe {
            addr_reg.write((sector * SECTOR_SIZE) as u32);
            cmd_reg.write(0xD8);
        }
        Ok(())
    }
}

/// In-memory NOR flash backing (used for host unit tests and simulators).
pub struct RamFlash {
    pub bytes: [u8; 8192],
}

impl RamFlash {
    pub const fn new() -> Self {
        Self {
            bytes: [0xFF; 8192],
        }
    }
}

impl Default for RamFlash {
    fn default() -> Self {
        Self::new()
    }
}

impl NorFlash for RamFlash {
    fn read(&self, offset: usize, buf: &mut [u8]) -> Result<(), FlashError> {
        if offset.saturating_add(buf.len()) > self.bytes.len() {
            return Err(FlashError::OutOfBounds);
        }
        buf.copy_from_slice(&self.bytes[offset..offset + buf.len()]);
        Ok(())
    }

    fn write(&mut self, offset: usize, data: &[u8]) -> Result<(), FlashError> {
        if offset.saturating_add(data.len()) > self.bytes.len() {
            return Err(FlashError::OutOfBounds);
        }
        let mut i = 0;
        while i < data.len() {
            self.bytes[offset + i] &= data[i];
            i += 1;
        }
        Ok(())
    }

    fn erase_sector(&mut self, sector: usize) -> Result<(), FlashError> {
        let start = sector * SECTOR_SIZE;
        if start + SECTOR_SIZE > self.bytes.len() {
            return Err(FlashError::OutOfBounds);
        }
        let mut i = 0;
        while i < SECTOR_SIZE {
            self.bytes[start + i] = 0xFF;
            i += 1;
        }
        Ok(())
    }
}
