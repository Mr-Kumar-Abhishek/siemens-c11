use c11_arch::mmio::{ReadOnly, WriteOnly};

const UART_BASE: usize = 0x5000_6000;
const UART_STATUS: usize = UART_BASE;
const UART_DATA: usize = UART_BASE + 0x04;

/// Proprietary Siemens bottom service-port UART FIFO (no USB, IR, or Bluetooth).
pub struct ServiceUart;

impl ServiceUart {
    pub const fn new() -> Self {
        Self
    }

    pub unsafe fn read_byte(&self) -> Option<u8> {
        let status = ReadOnly::<u32>::new(UART_STATUS);
        if (unsafe { status.read() } & 0x1) == 0 {
            return None;
        }
        Some(unsafe { ReadOnly::<u8>::new(UART_DATA).read() })
    }

    pub unsafe fn write_bytes(&self, bytes: &[u8]) {
        let data = WriteOnly::<u8>::new(UART_DATA);
        let mut i = 0;
        while i < bytes.len() {
            unsafe {
                data.write(bytes[i]);
            }
            i += 1;
        }
    }
}
