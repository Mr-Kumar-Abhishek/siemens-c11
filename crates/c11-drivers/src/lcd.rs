use c11_arch::mmio::WriteOnly;

pub const LCD_ROWS: usize = 3;
pub const LCD_COLS: usize = 12;
pub const LCD_BYTES: usize = LCD_ROWS * LCD_COLS;

const LCD_CTRL_BASE: usize = 0x5000_0000;
const LCD_BACKLIGHT_REG: usize = LCD_CTRL_BASE + 0x04;
const LCD_ICONS_REG: usize = LCD_CTRL_BASE + 0x08;
const LCD_CHAR_BASE: usize = LCD_CTRL_BASE + 0x10;

/// Fixed icon row on the Siemens C11 monochrome alphanumeric LCD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StatusIcons {
    pub signal_bars: u8,
    pub battery_bars: u8,
    pub sms_unread: bool,
    pub key_locked: bool,
    pub silent: bool,
    pub in_call: bool,
}

impl StatusIcons {
    pub const fn new() -> Self {
        Self {
            signal_bars: 4,
            battery_bars: 4,
            sms_unread: false,
            key_locked: false,
            silent: false,
            in_call: false,
        }
    }

    /// Pack all status icons into a single `u32` bitfield for MMIO and WASM FFI.
    pub const fn pack_u32(&self) -> u32 {
        let sig = (self.signal_bars & 0x7) as u32;
        let bat = ((self.battery_bars & 0x7) as u32) << 3;
        let sms = if self.sms_unread { 1 << 6 } else { 0 };
        let lck = if self.key_locked { 1 << 7 } else { 0 };
        let sil = if self.silent { 1 << 8 } else { 0 };
        let call = if self.in_call { 1 << 9 } else { 0 };
        sig | bat | sms | lck | sil | call
    }
}

/// 3-line × 12-character alphanumeric monochrome LCD buffer.
#[derive(Clone, Copy)]
pub struct AlphaLcd {
    pub rows: [[u8; LCD_COLS]; LCD_ROWS],
    pub icons: StatusIcons,
    pub backlight: bool,
}

impl AlphaLcd {
    pub const fn new() -> Self {
        Self {
            rows: [[b' '; LCD_COLS]; LCD_ROWS],
            icons: StatusIcons::new(),
            backlight: true,
        }
    }

    pub fn clear(&mut self) {
        self.rows = [[b' '; LCD_COLS]; LCD_ROWS];
    }

    /// Write an ASCII/Latin-1 string to `row` (0..3), truncating or space-padding to 12 chars.
    pub fn write_line(&mut self, row: usize, text: &str) {
        if row >= LCD_ROWS {
            return;
        }
        let mut buf = [b' '; LCD_COLS];
        let bytes = text.as_bytes();
        let n = if bytes.len() < LCD_COLS {
            bytes.len()
        } else {
            LCD_COLS
        };
        let mut i = 0;
        while i < n {
            let b = bytes[i];
            buf[i] = if (0x20..=0x7E).contains(&b) { b } else { b'?' };
            i += 1;
        }
        self.rows[row] = buf;
    }

    /// Write two aligned labels on a 12-char row (e.g. softkeys `Menu` and `Names`).
    pub fn write_softkeys(&mut self, left: &str, right: &str) {
        let mut buf = [b' '; LCD_COLS];
        let lb = left.as_bytes();
        let rb = right.as_bytes();
        let ln = lb.len().min(6);
        let mut i = 0;
        while i < ln {
            buf[i] = lb[i];
            i += 1;
        }
        let rn = rb.len().min(6);
        let start = LCD_COLS - rn;
        let mut j = 0;
        while j < rn {
            buf[start + j] = rb[j];
            j += 1;
        }
        self.rows[2] = buf;
    }

    pub fn line_str(&self, row: usize) -> &str {
        if row >= LCD_ROWS {
            return "";
        }
        core::str::from_utf8(&self.rows[row]).unwrap_or("")
    }

    pub fn as_bytes(&self) -> &[u8; LCD_BYTES] {
        // SAFETY: [[u8; 12]; 3] has identical layout and alignment to [u8; 36].
        unsafe { &*(self.rows.as_ptr() as *const [u8; LCD_BYTES]) }
    }
}

impl Default for AlphaLcd {
    fn default() -> Self {
        Self::new()
    }
}

/// Memory-mapped Siemens C11 alphanumeric LCD controller.
pub struct AlphaLcdController;

impl AlphaLcdController {
    pub const fn new() -> Self {
        Self
    }

    pub unsafe fn init(&self) {
        let ctrl = WriteOnly::<u32>::new(LCD_CTRL_BASE);
        unsafe {
            ctrl.write(0x0001);
        }
    }

    pub unsafe fn set_backlight(&self, on: bool) {
        let reg = WriteOnly::<u32>::new(LCD_BACKLIGHT_REG);
        unsafe {
            reg.write(if on { 1 } else { 0 });
        }
    }

    pub unsafe fn flush(&self, lcd: &AlphaLcd) {
        let icons_reg = WriteOnly::<u32>::new(LCD_ICONS_REG);
        unsafe {
            icons_reg.write(lcd.icons.pack_u32());
        }
        let bytes = lcd.as_bytes();
        let mut i = 0;
        while i < LCD_BYTES {
            let reg = WriteOnly::<u8>::new(LCD_CHAR_BASE + i);
            unsafe {
                reg.write(bytes[i]);
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcd_3x12_truncates_and_pads() {
        let mut lcd = AlphaLcd::new();
        lcd.write_line(0, "SIEMENS C11 EXTRA");
        lcd.write_line(1, "OK");
        lcd.write_softkeys("Menu", "Names");

        assert_eq!(lcd.line_str(0), "SIEMENS C11 ");
        assert_eq!(lcd.line_str(1), "OK          ");
        assert_eq!(lcd.line_str(2), "Menu   Names");
        assert_eq!(lcd.as_bytes().len(), 36);
    }

    #[test]
    fn status_icons_pack_roundtrip() {
        let icons = StatusIcons {
            signal_bars: 3,
            battery_bars: 2,
            sms_unread: true,
            key_locked: true,
            silent: false,
            in_call: true,
        };
        let packed = icons.pack_u32();
        assert_eq!(packed & 0x7, 3);
        assert_eq!((packed >> 3) & 0x7, 2);
        assert_ne!(packed & (1 << 6), 0);
        assert_ne!(packed & (1 << 7), 0);
        assert_eq!(packed & (1 << 8), 0);
        assert_ne!(packed & (1 << 9), 0);
    }
}
