use c11_drivers::keypad::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Upper,
    Lower,
    Digit,
}

/// Classic 1998 Siemens C11 multi-tap text entry (no T9 predictive text).
pub struct MultiTap {
    pub buf: [u8; 64],
    pub len: usize,
    pub mode: InputMode,
    last_key: Option<Key>,
    tap_idx: usize,
    idle_ms: u32,
}

impl MultiTap {
    pub const fn new() -> Self {
        Self {
            buf: [0; 64],
            len: 0,
            mode: InputMode::Upper,
            last_key: None,
            tap_idx: 0,
            idle_ms: 0,
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
        self.last_key = None;
        self.tap_idx = 0;
        self.idle_ms = 0;
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    pub fn tick(&mut self, ms: u32) {
        if self.last_key.is_some() {
            self.idle_ms = self.idle_ms.saturating_add(ms);
            if self.idle_ms >= 800 {
                self.last_key = None;
                self.tap_idx = 0;
            }
        }
    }

    pub fn cycle_mode(&mut self) {
        self.mode = match self.mode {
            InputMode::Upper => InputMode::Lower,
            InputMode::Lower => InputMode::Digit,
            InputMode::Digit => InputMode::Upper,
        };
        self.last_key = None;
    }

    pub fn backspace(&mut self) {
        if self.len > 0 {
            self.len -= 1;
        }
        self.last_key = None;
    }

    fn key_chars(key: Key, upper: bool) -> &'static [u8] {
        match (key, upper) {
            (Key::Num0, _) => b" 0",
            (Key::Num1, _) => b".,?!1",
            (Key::Num2, true) => b"ABC2",
            (Key::Num2, false) => b"abc2",
            (Key::Num3, true) => b"DEF3",
            (Key::Num3, false) => b"def3",
            (Key::Num4, true) => b"GHI4",
            (Key::Num4, false) => b"ghi4",
            (Key::Num5, true) => b"JKL5",
            (Key::Num5, false) => b"jkl5",
            (Key::Num6, true) => b"MNO6",
            (Key::Num6, false) => b"mno6",
            (Key::Num7, true) => b"PQRS7",
            (Key::Num7, false) => b"pqrs7",
            (Key::Num8, true) => b"TUV8",
            (Key::Num8, false) => b"tuv8",
            (Key::Num9, true) => b"WXYZ9",
            (Key::Num9, false) => b"wxyz9",
            _ => b"",
        }
    }

    pub fn press(&mut self, key: Key) {
        if key == Key::Star {
            self.cycle_mode();
            return;
        }
        if key == Key::Hash {
            self.backspace();
            return;
        }

        if self.mode == InputMode::Digit {
            if let Some(ch) = key.digit_char() {
                if self.len < self.buf.len() {
                    self.buf[self.len] = ch;
                    self.len += 1;
                }
            }
            self.last_key = None;
            return;
        }

        let chars = Self::key_chars(key, self.mode == InputMode::Upper);
        if chars.is_empty() {
            return;
        }

        if self.last_key == Some(key) && self.len > 0 {
            self.tap_idx = (self.tap_idx + 1) % chars.len();
            self.buf[self.len - 1] = chars[self.tap_idx];
        } else if self.len < self.buf.len() {
            self.tap_idx = 0;
            self.buf[self.len] = chars[0];
            self.len += 1;
            self.last_key = Some(key);
        }
        self.idle_ms = 0;
    }
}

impl Default for MultiTap {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multitap_types_hi() {
        let mut mt = MultiTap::new();
        // 'H' = 2x Num4
        mt.press(Key::Num4);
        mt.press(Key::Num4);
        mt.tick(900);
        // 'I' = 3x Num4
        mt.press(Key::Num4);
        mt.press(Key::Num4);
        mt.press(Key::Num4);
        assert_eq!(mt.as_str(), "HI");
    }
}
